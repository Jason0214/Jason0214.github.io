use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use url::Url;

#[derive(Debug, Clone, Deserialize)]
pub struct WechatConfig {
    pub site: SiteConfig,
    pub theme: ThemeConfig,
    #[serde(default)]
    pub links: LinksConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SiteConfig {
    pub base_url: String,
    #[serde(default)]
    pub blog_name: String,
    pub mermaid_js: String,
    pub mermaid_theme_js: String,
    #[serde(default = "default_output_dir")]
    pub output_dir: String,
}

fn default_output_dir() -> String {
    ".wechat-export".to_string()
}

#[derive(Debug, Clone, Deserialize)]
pub struct ThemeConfig {
    #[serde(default = "default_accent")]
    pub accent: String,
    #[serde(default = "default_ink")]
    pub ink: String,
    #[serde(default = "default_muted")]
    pub muted: String,
    #[serde(default = "default_surface")]
    pub surface: String,
    #[serde(default = "default_border")]
    pub border: String,
    #[serde(default = "default_code_bg")]
    pub code_bg: String,
    #[serde(default = "default_code_fg")]
    pub code_fg: String,
}

fn default_accent() -> String { "#2f9e6e".into() }
fn default_ink() -> String { "#22292f".into() }
fn default_muted() -> String { "#64748b".into() }
fn default_surface() -> String { "#f8f9fa".into() }
fn default_border() -> String { "#e5e7eb".into() }
fn default_code_bg() -> String { "#282c34".into() }
fn default_code_fg() -> String { "#abb2bf".into() }

#[derive(Debug, Clone, Default, Deserialize)]
pub struct LinksConfig {
    #[serde(default)]
    pub drop_domains: Vec<String>,
    #[serde(default)]
    pub clickable_domains: Vec<String>,
    #[serde(default)]
    pub replacements: HashMap<String, String>,
    #[serde(default)]
    pub pin: Vec<String>,
    #[serde(default)]
    pub read_more_url: Option<String>,
    #[serde(default)]
    pub read_more_note: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct LinksOverrideFile {
    #[serde(default)]
    pub replacements: HashMap<String, String>,
    #[serde(default)]
    pub pin: Vec<String>,
    #[serde(default)]
    pub read_more_url: Option<String>,
    #[serde(default)]
    pub read_more_note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkDecision {
    InternalAnchor,
    Clickable(String),
    Footnote { url: String, replaced_from: Option<String> },
    Dropped { original_url: String, reason: String },
}

#[derive(Debug, Clone, Serialize)]
pub struct DroppedLinkRecord {
    pub text: String,
    pub original_url: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ReplacedLinkRecord {
    pub text: String,
    pub from_url: String,
    pub to_url: String,
}

impl WechatConfig {
    pub fn load(path: &Path) -> Result<Self> {
        let raw = fs::read_to_string(path)
            .with_context(|| format!("Failed to read config file {}", path.display()))?;
        let cfg: WechatConfig = toml::from_str(&raw)
            .with_context(|| format!("Failed to parse TOML in {}", path.display()))?;
        Ok(cfg)
    }

    pub fn merge_links_map(&mut self, map_path: &Path) -> Result<()> {
        let raw = fs::read_to_string(map_path)
            .with_context(|| format!("Failed to read links map {}", map_path.display()))?;
        let parsed: LinksOverrideFile = toml::from_str(&raw)
            .with_context(|| format!("Failed to parse links map TOML {}", map_path.display()))?;
        for (k, v) in parsed.replacements {
            self.links.replacements.insert(k, v);
        }
        for url in parsed.pin {
            if !url.trim().is_empty() {
                self.links.pin.push(url);
            }
        }
        if parsed.read_more_url.is_some() {
            self.links.read_more_url = parsed.read_more_url;
        }
        if parsed.read_more_note.is_some() {
            self.links.read_more_note = parsed.read_more_note;
        }
        Ok(())
    }

    pub fn decide_link(&self, raw_href: &str, post_permalink: &str) -> LinkDecision {
        let href = raw_href.trim();
        if href.is_empty() || href.starts_with('#') {
            return LinkDecision::InternalAnchor;
        }
        // Same-page anchor rendered as full permalink by Zola (e.g. https://site/slug/#section)
        let norm_perm = post_permalink.trim_end_matches('/');
        if href.starts_with(norm_perm) && href[norm_perm.len()..].starts_with("/#") {
            return LinkDecision::InternalAnchor;
        }

        // Check exact or normalized replacement first
        let replacement = self
            .links
            .replacements
            .get(href)
            .or_else(|| self.links.replacements.get(href.trim_end_matches('/')));

        if let Some(target) = replacement {
            let trimmed = target.trim();
            if trimmed.is_empty() {
                return LinkDecision::Dropped {
                    original_url: href.to_string(),
                    reason: "explicitly dropped via replacements map".to_string(),
                };
            }
            if self.is_clickable(trimmed) {
                return LinkDecision::Clickable(trimmed.to_string());
            }
            return LinkDecision::Footnote {
                url: trimmed.to_string(),
                replaced_from: Some(href.to_string()),
            };
        }

        if self.is_clickable(href) {
            return LinkDecision::Clickable(href.to_string());
        }

        if self.is_dropped_domain(href) {
            return LinkDecision::Dropped {
                original_url: href.to_string(),
                reason: "blocked domain (no Bilibili/allowed replacement provided)".to_string(),
            };
        }

        LinkDecision::Footnote {
            url: href.to_string(),
            replaced_from: None,
        }
    }

    fn host_of(url_str: &str) -> Option<String> {
        Url::parse(url_str)
            .ok()
            .and_then(|u| u.host_str().map(|h| h.to_ascii_lowercase()))
    }

    fn is_clickable(&self, url_str: &str) -> bool {
        let Some(host) = Self::host_of(url_str) else {
            return false;
        };
        self.links
            .clickable_domains
            .iter()
            .any(|d| host == d.to_ascii_lowercase() || host.ends_with(&format!(".{}", d.to_ascii_lowercase())))
    }

    fn is_dropped_domain(&self, url_str: &str) -> bool {
        let Some(host) = Self::host_of(url_str) else {
            return false;
        };
        self.links
            .drop_domains
            .iter()
            .any(|d| host == d.to_ascii_lowercase() || host.ends_with(&format!(".{}", d.to_ascii_lowercase())))
    }
}
