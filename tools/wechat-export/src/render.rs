use crate::config::{
    DroppedLinkRecord, LinkDecision, ReplacedLinkRecord, ThemeConfig, WechatConfig,
};
use crate::media::MediaManager;
use crate::mermaid::{render_mermaid_to_png, render_svg_to_png};
use anyhow::{anyhow, Result};
use scraper::{ElementRef, Html, Node, Selector};
use serde::Serialize;
use std::path::Path;

#[derive(Debug, Clone, Serialize)]
pub struct Footnote {
    pub index: usize,
    pub label: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct WechatLinkRecord {
    pub text: String,
    pub url: String,
}

pub struct RenderOutput {
    pub title: String,
    pub summary: String,
    pub article_html: String,
    pub footnotes: Vec<Footnote>,
    pub dropped_links: Vec<DroppedLinkRecord>,
    pub replaced_links: Vec<ReplacedLinkRecord>,
    pub wechat_links: Vec<WechatLinkRecord>,
    pub has_audio: bool,
    pub has_interactive: bool,
    pub mermaid_count: usize,
}

struct RenderCtx<'a> {
    cfg: &'a WechatConfig,
    media: &'a mut MediaManager,
    post_permalink: String,
    mermaid_js_abs: &'a Path,
    mermaid_theme_js_abs: &'a Path,
    work_dir: &'a Path,
    footnotes: Vec<Footnote>,
    dropped_links: Vec<DroppedLinkRecord>,
    replaced_links: Vec<ReplacedLinkRecord>,
    wechat_links: Vec<WechatLinkRecord>,
    has_audio: bool,
    has_interactive: bool,
    mermaid_count: usize,
    in_table_cell: bool,
}

impl<'a> RenderCtx<'a> {
    fn t(&self) -> &ThemeConfig {
        &self.cfg.theme
    }

    fn add_footnote(&mut self, label: &str, url: &str) -> String {
        if let Some(existing) = self.footnotes.iter().find(|f| f.url == url) {
            return format!("@@WX_FN_{}@@", existing.index);
        }
        let raw_id = self.footnotes.len() + 1;
        self.footnotes.push(Footnote {
            index: raw_id,
            label: label.trim().to_string(),
            url: url.to_string(),
        });
        format!("@@WX_FN_{raw_id}@@")
    }

    fn render_children(&mut self, el: ElementRef) -> Result<String> {
        let mut out = String::new();
        for child in el.children() {
            match child.value() {
                Node::Text(txt) => {
                    out.push_str(&escape_html(txt));
                }
                Node::Element(_) => {
                    if let Some(child_el) = ElementRef::wrap(child) {
                        out.push_str(&self.render_element(child_el)?);
                    }
                }
                _ => {}
            }
        }
        Ok(out)
    }

    fn render_element(&mut self, el: ElementRef) -> Result<String> {
        let tag = el.value().name();
        let classes: Vec<&str> = el.value().classes().collect();

        // Skip Zola anchor links inside headings & continue-reading marker
        if tag == "a" && classes.contains(&"zola-anchor") {
            return Ok(String::new());
        }
        if tag == "span" && el.value().id() == Some("continue-reading") {
            return Ok(String::new());
        }

        // Custom Zola components
        if tag == "figure" && classes.contains(&"blog-diagram") {
            return self.render_diagram(el);
        }
        if tag == "figure" && classes.contains(&"blog-frame") {
            return self.render_frame(el);
        }
        if tag == "figure" && classes.contains(&"blog-compare") {
            return self.render_compare(el);
        }
        if tag == "div" && classes.contains(&"blog-video-card") {
            return self.render_video_card(el);
        }
        if tag == "div" && classes.contains(&"blog-link-card") {
            return self.render_link_card(el);
        }
        if tag == "figure" && (classes.contains(&"blog-anim") || classes.contains(&"blog-stage")) {
            self.has_interactive = true;
            return self.render_interactive_placeholder(el);
        }
        if tag == "button" && classes.contains(&"audio-pill") {
            return self.render_audio_pill(el);
        }

        match tag {
            "h2" => {
                let inner = self.render_children(el)?;
                let t = self.t().clone();
                Ok(format!(
                    r##"<h2 style="margin: 28px 0 14px; padding: 0 0 8px 10px; border-left: 4px solid {accent}; border-bottom: 1px solid {border}; font-size: 18px; font-weight: 700; line-height: 1.4; color: {ink};">{inner}</h2>"##,
                    accent = t.accent,
                    border = t.border,
                    ink = t.ink
                ))
            }
            "h3" => {
                let inner = self.render_children(el)?;
                let t = self.t().clone();
                Ok(format!(
                    r##"<h3 style="margin: 22px 0 10px; font-size: 16px; font-weight: 700; line-height: 1.45; color: {ink};"><span style="color: {accent}; margin-right: 6px;">&#9679;</span>{inner}</h3>"##,
                    accent = t.accent,
                    ink = t.ink
                ))
            }
            "h4" => {
                let inner = self.render_children(el)?;
                let t = self.t().clone();
                Ok(format!(
                    r##"<h4 style="margin: 18px 0 8px; font-size: 15px; font-weight: 700; color: {ink};">{inner}</h4>"##,
                    ink = t.ink
                ))
            }
            "p" => {
                let inner = self.render_children(el)?;
                if inner.trim().is_empty() {
                    return Ok(String::new());
                }
                let t = self.t().clone();
                Ok(format!(
                    r##"<p style="margin: 0 0 15px; font-size: 15px; line-height: 1.8; color: {ink}; letter-spacing: 0.02em; word-break: break-word;">{inner}</p>"##,
                    ink = t.ink
                ))
            }
            "blockquote" => {
                let inner = self.render_children(el)?;
                let t = self.t().clone();
                Ok(format!(
                    r##"<blockquote style="margin: 16px 0; padding: 12px 14px; background: {surface}; border-left: 3px solid {accent}; border-radius: 0 6px 6px 0; color: #475569; font-size: 14px; line-height: 1.75;">{inner}</blockquote>"##,
                    surface = t.surface,
                    accent = t.accent
                ))
            }
            "ul" => {
                let inner = self.render_children(el)?;
                Ok(format!(
                    r##"<ul style="margin: 0 0 16px; padding-left: 20px; font-size: 15px; line-height: 1.8; color: {ink};">{inner}</ul>"##,
                    ink = self.t().ink
                ))
            }
            "ol" => {
                let inner = self.render_children(el)?;
                Ok(format!(
                    r##"<ol style="margin: 0 0 16px; padding-left: 22px; font-size: 15px; line-height: 1.8; color: {ink};">{inner}</ol>"##,
                    ink = self.t().ink
                ))
            }
            "li" => {
                let inner = self.render_children(el)?;
                Ok(format!(
                    r##"<li style="margin: 0 0 6px; font-size: 15px; line-height: 1.78;">{inner}</li>"##
                ))
            }
            "hr" => Ok(format!(
                r##"<hr style="border: none; border-top: 1px solid {border}; margin: 24px 0;" />"##,
                border = self.t().border
            )),
            "strong" | "b" => {
                let inner = self.render_children(el)?;
                Ok(format!(
                    r##"<strong style="font-weight: 700; color: {ink};">{inner}</strong>"##,
                    ink = self.t().ink
                ))
            }
            "em" | "i" => {
                let inner = self.render_children(el)?;
                Ok(format!(r##"<em style="font-style: italic;">{inner}</em>"##))
            }
            "br" => Ok("<br />".to_string()),
            "code" => {
                let inner = self.render_children(el)?;
                Ok(format!(
                    r##"<code style="font-family: Menlo, Monaco, Consolas, monospace; font-size: 13px; color: #1b6b4a; background: #eef6f2; padding: 2px 5px; border-radius: 4px; word-break: break-all;">{inner}</code>"##
                ))
            }
            "pre" => self.render_pre(el),
            "table" => self.render_table(el),
            "a" => self.render_link(el),
            "img" => {
                if let Some(src) = el.value().attr("src") {
                    let alt = el.value().attr("alt").unwrap_or("");
                    let rec = self.media.register_local_image(src)?;
                    Ok(format!(
                        r##"<img src="{src}" alt="{alt}" style="display: block; max-width: 100%; height: auto; margin: 14px auto; border-radius: 6px;" />"##,
                        src = escape_attr(&rec.html_src),
                        alt = escape_attr(alt)
                    ))
                } else {
                    Ok(String::new())
                }
            }
            "div" | "section" | "span" => self.render_children(el),
            _ => self.render_children(el),
        }
    }

    fn render_pre(&mut self, el: ElementRef) -> Result<String> {
        let code_sel = Selector::parse("code").unwrap();
        if let Some(code_el) = el.select(&code_sel).next() {
            let lang = code_el.value().attr("data-lang").unwrap_or("");
            if lang.eq_ignore_ascii_case("mermaid") {
                let raw_src: String = code_el.text().collect();
                let trimmed = raw_src.trim();
                self.mermaid_count += 1;
                let idx = self.mermaid_count;
                let (abs_path, rec) =
                    self.media.register_generated_image(&format!("mermaid-{idx}"), "png");
                render_mermaid_to_png(
                    trimmed,
                    self.mermaid_js_abs,
                    self.mermaid_theme_js_abs,
                    &abs_path,
                    self.work_dir,
                    idx,
                )?;
                let rec = self.media.finalize_generated_image(rec, &abs_path);
                let t = self.t().clone();
                return Ok(format!(
                    r##"<section style="margin: 18px 0; padding: 8px; background: #ffffff; border: 1px solid {border}; border-radius: 8px; text-align: center;"><img src="{src}" alt="Mermaid 流程图 {idx}" style="display: block; width: 100%; height: auto; margin: 0 auto; border-radius: 4px;" /></section>"##,
                    border = t.border,
                    src = escape_attr(&rec.html_src),
                    idx = idx
                ));
            }

            // Regular syntax-highlighted code block (preserve Zola Giallo inline styles!)
            let raw_highlighted = extract_giallo_inline_html(code_el);
            let highlighted_html = raw_highlighted
                .strip_suffix("<br />")
                .unwrap_or(&raw_highlighted);
            let t = self.t().clone();

            return Ok(format!(
                r##"<section style="margin: 16px 0; border-radius: 8px; overflow: hidden; background: {bg}; border: 1px solid #323842;"><pre style="margin: 0; padding: 12px 14px; overflow-x: auto; -webkit-overflow-scrolling: touch; background: {bg}; font-family: Menlo, Monaco, Consolas, monospace; font-size: 11.5px; line-height: 1.65; color: {fg}; white-space: pre-wrap; word-break: break-word; overflow-wrap: anywhere; tab-size: 2;"><code style="display: block; background: transparent; padding: 0; border: none; border-radius: 0; font-family: Menlo, Monaco, Consolas, monospace; font-size: 11.5px; line-height: 1.65; color: {fg}; white-space: pre-wrap; word-break: break-word; overflow-wrap: anywhere;">{highlighted_html}</code></pre></section>"##,
                bg = t.code_bg,
                fg = t.code_fg
            ));
        }

        let text: String = el.text().collect();
        let mut at_line_start = true;
        let formatted_raw = format_wechat_code_text(&text, &mut at_line_start);
        let formatted = formatted_raw
            .strip_suffix("<br />")
            .unwrap_or(&formatted_raw);
        let t = self.t().clone();
        Ok(format!(
            r##"<section style="margin: 16px 0; border-radius: 8px; overflow: hidden; background: {bg}; border: 1px solid #323842;"><pre style="margin: 0; padding: 12px 14px; overflow-x: auto; -webkit-overflow-scrolling: touch; background: {bg}; font-family: Menlo, Consolas, monospace; font-size: 11.5px; line-height: 1.65; color: {fg}; white-space: pre-wrap; word-break: break-word; overflow-wrap: anywhere;"><code style="display: block; background: transparent; padding: 0; border: none; border-radius: 0; font-family: Menlo, Consolas, monospace; font-size: 11.5px; line-height: 1.65; color: {fg}; white-space: pre-wrap; word-break: break-word; overflow-wrap: anywhere;">{formatted}</code></pre></section>"##,
            bg = t.code_bg,
            fg = t.code_fg
        ))
    }

    fn render_diagram(&mut self, el: ElementRef) -> Result<String> {
        let svg_sel = Selector::parse("svg").unwrap();
        let cap_sel = Selector::parse("figcaption").unwrap();
        let Some(svg_el) = el.select(&svg_sel).next() else {
            return Ok(String::new());
        };
        self.mermaid_count += 1;
        let idx = self.mermaid_count;
        let (abs_path, rec) = self.media.register_generated_image(&format!("diagram-{idx}"), "png");
        render_svg_to_png(&svg_el.html(), &abs_path, self.work_dir, idx)?;
        let rec = self.media.finalize_generated_image(rec, &abs_path);

        let caption_html = if let Some(cap) = el.select(&cap_sel).next() {
            let cap_inner = self.render_children(cap)?;
            let trimmed = cap_inner.trim();
            if trimmed.is_empty() {
                String::new()
            } else {
                format!(
                    r##"<p style="margin: 8px 0 0; text-align: center; font-size: 12.5px; line-height: 1.5; color: {muted};">{trimmed}</p>"##,
                    muted = self.t().muted
                )
            }
        } else {
            String::new()
        };

        let t = self.t().clone();
        Ok(format!(
            r##"<section style="margin: 18px 0; padding: 8px; background: #ffffff; border: 1px solid {border}; border-radius: 8px; text-align: center;"><img src="{src}" alt="Diagram {idx}" style="display: block; width: 100%; height: auto; margin: 0 auto; border-radius: 4px;" />{caption_html}</section>"##,
            border = t.border,
            src = escape_attr(&rec.html_src),
            idx = idx
        ))
    }

    fn render_frame(&mut self, el: ElementRef) -> Result<String> {
        let img_sel = Selector::parse("img").unwrap();
        let cap_sel = Selector::parse("figcaption").unwrap();

        let img_el = el
            .select(&img_sel)
            .next()
            .ok_or_else(|| anyhow!("blog-frame missing <img>"))?;
        let src = img_el.value().attr("src").unwrap_or("");
        let alt = img_el.value().attr("alt").unwrap_or("");
        let rec = self.media.register_local_image(src)?;

        let cap_html = if let Some(cap) = el.select(&cap_sel).next() {
            let cap_inner = self.render_children(cap)?;
            format!(
                r##"<p style="margin: 8px 4px 0; font-size: 12.5px; line-height: 1.55; color: {muted}; text-align: center;">{cap_inner}</p>"##,
                muted = self.t().muted
            )
        } else {
            String::new()
        };

        let is_dark = el.value().classes().any(|c| c == "is-tone-dark");
        let mat_bg = if is_dark { "#141920" } else { "#faf9f6" };
        let mat_border = if is_dark { "#232c38" } else { self.t().border.as_str() };

        Ok(format!(
            r##"<section style="margin: 18px 0; text-align: center;"><section style="padding: 8px; background: {mat_bg}; border: 1px solid {mat_border}; border-radius: 8px;"><img src="{src}" alt="{alt}" style="display: block; width: 100%; height: auto; border-radius: 4px;" /></section>{cap_html}</section>"##,
            src = escape_attr(&rec.html_src),
            alt = escape_attr(alt)
        ))
    }

    fn render_compare(&mut self, el: ElementRef) -> Result<String> {
        let before_sel = Selector::parse("img.is-before").unwrap();
        let after_sel = Selector::parse("img.is-after").unwrap();
        let cap_sel = Selector::parse("figcaption").unwrap();

        let before_src = el
            .select(&before_sel)
            .next()
            .and_then(|e| e.value().attr("src"))
            .unwrap_or("");
        let after_src = el
            .select(&after_sel)
            .next()
            .and_then(|e| e.value().attr("src"))
            .unwrap_or("");

        let rec = self.media.composite_compare(before_src, after_src)?;
        let cap_html = if let Some(cap) = el.select(&cap_sel).next() {
            let inner = self.render_children(cap)?;
            format!(
                r##"<p style="margin: 8px 4px 0; font-size: 12.5px; line-height: 1.55; color: {muted}; text-align: center;">{inner}（左：处理前 / 右：处理后）</p>"##,
                muted = self.t().muted
            )
        } else {
            String::new()
        };

        Ok(format!(
            r##"<section style="margin: 18px 0; text-align: center;"><section style="padding: 8px; background: #faf9f6; border: 1px solid {border}; border-radius: 8px;"><img src="{src}" alt="前后对比图" style="display: block; width: 100%; height: auto; border-radius: 4px;" /></section>{cap_html}</section>"##,
            border = self.t().border,
            src = escape_attr(&rec.html_src)
        ))
    }

    fn render_video_card(&mut self, el: ElementRef) -> Result<String> {
        let link_sel = Selector::parse("a.bvc-link").unwrap();
        let img_sel = Selector::parse("img").unwrap();
        let title_sel = Selector::parse(".bvc-title").unwrap();
        let desc_sel = Selector::parse(".bvc-desc").unwrap();
        let platform_sel = Selector::parse(".bvc-platform").unwrap();
        let dur_sel = Selector::parse(".bvc-duration").unwrap();

        let href = el
            .select(&link_sel)
            .next()
            .and_then(|a| a.value().attr("href"))
            .unwrap_or("");
        let title = el
            .select(&title_sel)
            .next()
            .map(|e| e.text().collect::<String>())
            .unwrap_or_default()
            .trim()
            .to_string();
        let desc = el
            .select(&desc_sel)
            .next()
            .map(|e| e.text().collect::<String>())
            .unwrap_or_default()
            .trim()
            .to_string();
        let platform = el
            .select(&platform_sel)
            .next()
            .map(|e| e.text().collect::<String>())
            .unwrap_or_else(|| "Video".to_string())
            .trim()
            .to_string();
        let duration = el
            .select(&dur_sel)
            .next()
            .map(|e| e.text().collect::<String>())
            .unwrap_or_default()
            .trim()
            .to_string();

        let thumb_html = if let Some(img) = el.select(&img_sel).next() {
            if let Some(src) = img.value().attr("src") {
                let rec = self.media.register_local_image(src)?;
                format!(
                    r##"<img src="{src}" alt="{title}" style="display: block; width: 100%; height: auto; border-radius: 6px 6px 0 0;" />"##,
                    src = escape_attr(&rec.html_src),
                    title = escape_attr(&title)
                )
            } else {
                String::new()
            }
        } else {
            String::new()
        };

        let t = self.t().clone();
        let decision = self.cfg.decide_link(href, &self.post_permalink);
        let mut bv_badge = String::new();
        let mut read_more_hint = String::new();
        let read_more_norm = self
            .cfg
            .links
            .read_more_url
            .as_deref()
            .map(|s| s.trim().trim_end_matches('/'));
        let title_html = match decision {
            LinkDecision::Footnote { url, replaced_from } => {
                if let Some(orig) = replaced_from {
                    self.replaced_links.push(ReplacedLinkRecord {
                        text: title.clone(),
                        from_url: orig,
                        to_url: url.clone(),
                    });
                }
                let idx = self.add_footnote(&title, &url);
                if let Some(bv) = extract_bv_code(&url) {
                    bv_badge = format!(
                        r##" · <span style="font-family: Menlo, Consolas, monospace; font-size: 11px; color: {muted}; font-weight: 500;">{bv}</span>"##,
                        muted = t.muted,
                        bv = escape_html(&bv)
                    );
                }
                if read_more_norm == Some(url.trim().trim_end_matches('/')) {
                    read_more_hint = format!(
                        r##"<p style="margin: 6px 0 0; font-size: 12px; color: {accent};">点击文末「阅读原文」可直接跳转观看</p>"##,
                        accent = t.accent
                    );
                }
                format!(
                    r##"{title}<sup style="color: {accent}; font-size: 11px; margin-left: 2px;">[{idx}]</sup>"##,
                    title = escape_html(&title),
                    accent = t.accent,
                    idx = idx
                )
            }
            LinkDecision::Clickable(url) => {
                self.wechat_links.push(WechatLinkRecord {
                    text: title.clone(),
                    url: url.clone(),
                });
                format!(
                    r##"<a href="{url}" style="color: {ink}; text-decoration: none;">{title} &rarr;</a>"##,
                    url = escape_attr(&url),
                    ink = t.ink,
                    title = escape_html(&title)
                )
            }
            LinkDecision::Dropped { original_url, reason } => {
                self.dropped_links.push(DroppedLinkRecord {
                    text: title.clone(),
                    original_url,
                    reason,
                });
                escape_html(&title)
            }
            LinkDecision::InternalAnchor => escape_html(&title),
        };

        let meta_text = if duration.is_empty() {
            format!("{}{}", escape_html(&platform), bv_badge)
        } else {
            format!("{} · {}{}", escape_html(&platform), escape_html(&duration), bv_badge)
        };

        let desc_html = if desc.is_empty() {
            String::new()
        } else {
            format!(
                r##"<p style="margin: 6px 0 0; font-size: 13px; line-height: 1.6; color: {muted};">{desc}</p>"##,
                muted = t.muted,
                desc = escape_html(&desc)
            )
        };

        Ok(format!(
            r##"<section style="margin: 18px 0; border: 1px solid {border}; border-radius: 8px; overflow: hidden; background: {surface};">{thumb_html}<section style="padding: 12px 14px;"><p style="margin: 0 0 4px; font-size: 11.5px; color: {accent}; font-weight: 600; letter-spacing: 0.03em;">{meta_text}</p><p style="margin: 0; font-size: 15px; font-weight: 700; line-height: 1.45; color: {ink};">{title_html}</p>{desc_html}{read_more_hint}</section></section>"##,
            border = t.border,
            surface = t.surface,
            accent = t.accent,
            ink = t.ink
        ))
    }

    fn render_link_card(&mut self, el: ElementRef) -> Result<String> {
        let link_sel = Selector::parse("a.blc-link").unwrap();
        let title_sel = Selector::parse(".blc-title").unwrap();
        let desc_sel = Selector::parse(".blc-desc").unwrap();
        let source_sel = Selector::parse(".blc-source").unwrap();

        let href = el
            .select(&link_sel)
            .next()
            .and_then(|a| a.value().attr("href"))
            .unwrap_or("");
        let title = el
            .select(&title_sel)
            .next()
            .map(|e| e.text().collect::<String>())
            .unwrap_or_default()
            .trim()
            .to_string();
        let desc = el
            .select(&desc_sel)
            .next()
            .map(|e| e.text().collect::<String>())
            .unwrap_or_default()
            .trim()
            .to_string();
        let source = el
            .select(&source_sel)
            .next()
            .map(|e| e.text().collect::<String>())
            .unwrap_or_else(|| "延伸阅读".to_string())
            .trim()
            .to_string();

        let t = self.t().clone();
        let decision = self.cfg.decide_link(href, &self.post_permalink);

        let desc_html = if desc.is_empty() {
            String::new()
        } else {
            format!(
                r##"<p style="margin: 5px 0 0; font-size: 13px; line-height: 1.55; color: {muted};">{desc}</p>"##,
                muted = t.muted,
                desc = escape_html(&desc)
            )
        };

        match decision {
            LinkDecision::Clickable(url) => {
                self.wechat_links.push(WechatLinkRecord {
                    text: title.clone(),
                    url: url.clone(),
                });
                Ok(format!(
                    r##"<section style="margin: 16px 0; padding: 12px 14px; border: 1px solid {border}; border-left: 3px solid {accent}; border-radius: 6px; background: {surface};"><p style="margin: 0 0 4px; font-size: 11.5px; color: {accent}; font-weight: 600;">{source}</p><p style="margin: 0; font-size: 15px; font-weight: 700; line-height: 1.45;"><a href="{url}" style="color: {ink}; text-decoration: none;">{title} &rarr;</a></p>{desc_html}</section>"##,
                    border = t.border,
                    accent = t.accent,
                    surface = t.surface,
                    ink = t.ink,
                    source = escape_html(&source),
                    url = escape_attr(&url),
                    title = escape_html(&title)
                ))
            }
            LinkDecision::Footnote { url, replaced_from } => {
                if let Some(orig) = replaced_from {
                    self.replaced_links.push(ReplacedLinkRecord {
                        text: title.clone(),
                        from_url: orig,
                        to_url: url.clone(),
                    });
                }
                let idx = self.add_footnote(&title, &url);
                Ok(format!(
                    r##"<section style="margin: 16px 0; padding: 12px 14px; border: 1px solid {border}; border-left: 3px solid {accent}; border-radius: 6px; background: {surface};"><p style="margin: 0 0 4px; font-size: 11.5px; color: {accent}; font-weight: 600;">{source}</p><p style="margin: 0; font-size: 15px; font-weight: 700; line-height: 1.45; color: {ink};">{title}<sup style="color: {accent}; font-size: 11px; margin-left: 2px;">[{idx}]</sup></p>{desc_html}</section>"##,
                    border = t.border,
                    accent = t.accent,
                    surface = t.surface,
                    ink = t.ink,
                    source = escape_html(&source),
                    title = escape_html(&title)
                ))
            }
            LinkDecision::Dropped { original_url, reason } => {
                self.dropped_links.push(DroppedLinkRecord {
                    text: title.clone(),
                    original_url,
                    reason,
                });
                Ok(format!(
                    r##"<section style="margin: 16px 0; padding: 12px 14px; border: 1px solid {border}; border-left: 3px solid {accent}; border-radius: 6px; background: {surface};"><p style="margin: 0 0 4px; font-size: 11.5px; color: {muted};">{source}</p><p style="margin: 0; font-size: 15px; font-weight: 700; line-height: 1.45; color: {ink};">{title}</p>{desc_html}</section>"##,
                    border = t.border,
                    accent = t.accent,
                    surface = t.surface,
                    muted = t.muted,
                    ink = t.ink,
                    source = escape_html(&source),
                    title = escape_html(&title)
                ))
            }
            LinkDecision::InternalAnchor => Ok(String::new()),
        }
    }

    fn render_audio_pill(&mut self, el: ElementRef) -> Result<String> {
        self.has_audio = true;
        let src = el.value().attr("data-audio-src").unwrap_or("");
        let label = el.text().collect::<String>().replace('▶', "").trim().to_string();
        let t = self.t().clone();
        if self.in_table_cell {
            Ok(format!(
                r##"<span style="display: inline-block; font-size: 11.5px; color: {accent}; background: #eef6f2; padding: 2px 6px; border-radius: 10px; white-space: nowrap;">&#127911; 见音频</span>"##,
                accent = t.accent
            ))
        } else {
            let clean_label = if label.is_empty() {
                "音频原声".to_string()
            } else {
                label
            };
            let exported = if !src.is_empty() {
                Some(self.media.register_standalone_audio(src, &clean_label, self.work_dir)?)
            } else {
                None
            };
            if let Some(rec) = exported {
                Ok(format!(
                    r##"<section style="margin: 12px 0 16px; padding: 10px 14px; background: #eef6f2; border: 1px dashed {accent}; border-radius: 8px; font-size: 13px; color: #1b6b4a; line-height: 1.65;">&#127911; <strong>待插入微信原生音频：{clean_label}</strong>（约 {dur:.1} 秒）<br /><span style="font-size: 12px; color: #4b5563;">请在公众号编辑器顶部点「音频」上传 <code style="font-family: Menlo, monospace; font-size: 11.5px;">{file}</code> 插入此处，插完删掉本提示框即可。</span></section>"##,
                    accent = t.accent,
                    clean_label = escape_html(&clean_label),
                    dur = rec.duration_s,
                    file = escape_html(&rec.exported_file)
                ))
            } else {
                Ok(format!(
                    r##"<section style="margin: 12px 0 16px; padding: 10px 14px; background: #eef6f2; border: 1px solid #cce6da; border-radius: 8px; font-size: 13px; color: #1b6b4a;">&#127911; <strong>{clean_label}</strong>（音频原声可点击文末「阅读原文」试听）</section>"##,
                    clean_label = escape_html(&clean_label)
                ))
            }
        }
    }

    fn render_interactive_placeholder(&self, el: ElementRef) -> Result<String> {
        let title_sel = Selector::parse(".stage-title").unwrap();
        let title = el
            .select(&title_sel)
            .next()
            .map(|e| e.text().collect::<String>())
            .unwrap_or_else(|| "交互演示组件".to_string());
        let t = self.t();
        Ok(format!(
            r##"<section style="margin: 16px 0; padding: 14px; border: 1px dashed {border}; border-radius: 8px; background: {surface}; text-align: center; font-size: 13.5px; color: {muted};">&#10024; <strong>{title}</strong> 为交互式动画组件，请点击文末「阅读原文」在博客原页体验。</section>"##,
            border = t.border,
            surface = t.surface,
            muted = t.muted,
            title = escape_html(title.trim())
        ))
    }

    fn render_table(&mut self, el: ElementRef) -> Result<String> {
        let t = self.t().clone();
        let tr_sel = Selector::parse("tr").unwrap();
        let pill_sel = Selector::parse("button.audio-pill").unwrap();

        // Detect if this table contains multiple `.audio-pill` buttons (e.g. pronunciation table).
        // If so, merge them in row order into one WeChat-ready WAV and drop any pure-audio column
        // so the remaining columns breathe comfortably on 375px mobile screens.
        let mut table_audio_srcs: Vec<String> = Vec::new();
        let mut pure_audio_col: Option<usize> = None;
        let mut body_row_count = 0usize;
        let mut audio_col_hits: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();

        for (r_idx, tr) in el.select(&tr_sel).enumerate() {
            let mut col_idx = 0usize;
            let mut has_td = false;
            for child in tr.children() {
                if let Some(cell_el) = ElementRef::wrap(child) {
                    let cname = cell_el.value().name();
                    if cname == "td" || cname == "th" {
                        if cname == "td" {
                            has_td = true;
                            let pills: Vec<ElementRef> = cell_el.select(&pill_sel).collect();
                            for p in &pills {
                                if let Some(src) = p.value().attr("data-audio-src") {
                                    table_audio_srcs.push(src.to_string());
                                }
                            }
                            if !pills.is_empty() {
                                // Check if the cell ONLY contains audio-pill button(s)
                                let mut non_pill_text = cell_el.text().collect::<String>();
                                for p in &pills {
                                    let pt: String = p.text().collect();
                                    non_pill_text = non_pill_text.replace(&pt, "");
                                }
                                if non_pill_text.trim().is_empty() {
                                    *audio_col_hits.entry(col_idx).or_insert(0) += 1;
                                }
                            }
                        }
                        col_idx += 1;
                    }
                }
            }
            if has_td && r_idx > 0 {
                body_row_count += 1;
            }
        }

        let merged_audio_callout = if table_audio_srcs.len() >= 2 {
            self.has_audio = true;
            if body_row_count > 0 {
                for (c_idx, hits) in &audio_col_hits {
                    if *hits == body_row_count {
                        pure_audio_col = Some(*c_idx);
                        break;
                    }
                }
            }
            let count = table_audio_srcs.len();
            let rec = self.media.register_merged_audio(
                &table_audio_srcs,
                &format!("表格 {count} 段连读发音（按顺序，每段间隔 1.2 秒）"),
                1.2,
                self.work_dir,
            )?;
            format!(
                r##"<section style="margin: 14px 0 10px; padding: 10px 14px; background: #eef6f2; border: 1px dashed {accent}; border-radius: 8px; font-size: 13px; color: #1b6b4a; line-height: 1.65;">&#127911; <strong>待插入微信原生音频：按下方表格从上到下连读全部 {count} 段发音</strong>（约 {dur:.1} 秒）<br /><span style="font-size: 12px; color: #4b5563;">请在公众号编辑器顶部点「音频」上传 <code style="font-family: Menlo, monospace; font-size: 11.5px;">{file}</code> 插入此处，插完删掉本提示框即可。</span></section>"##,
                accent = t.accent,
                count = count,
                dur = rec.duration_s,
                file = escape_html(&rec.exported_file)
            )
        } else {
            String::new()
        };

        let mut rows_html = String::new();
        let mut is_first_row = true;
        for tr in el.select(&tr_sel) {
            let mut cells_html = String::new();
            let mut col_idx = 0usize;
            for child in tr.children() {
                if let Some(cell_el) = ElementRef::wrap(child) {
                    let cname = cell_el.value().name();
                    if cname == "th" || cname == "td" {
                        let skip = pure_audio_col == Some(col_idx);
                        col_idx += 1;
                        if skip {
                            continue;
                        }
                        let prev = self.in_table_cell;
                        self.in_table_cell = true;
                        let inner = self.render_children(cell_el)?;
                        self.in_table_cell = prev;

                        if cname == "th" || is_first_row {
                            cells_html.push_str(&format!(
                                r##"<th style="padding: 8px 6px; border: 1px solid {border}; background: {surface}; font-size: 12.5px; font-weight: 700; color: {ink}; text-align: left; vertical-align: top;">{inner}</th>"##,
                                border = t.border,
                                surface = t.surface,
                                ink = t.ink
                            ));
                        } else {
                            cells_html.push_str(&format!(
                                r##"<td style="padding: 8px 6px; border: 1px solid {border}; font-size: 12.5px; line-height: 1.55; color: {ink}; vertical-align: top;">{inner}</td>"##,
                                border = t.border,
                                ink = t.ink
                            ));
                        }
                    }
                }
            }
            if !cells_html.is_empty() {
                rows_html.push_str(&format!("<tr>{cells_html}</tr>"));
                is_first_row = false;
            }
        }

        Ok(format!(
            r##"{merged_audio_callout}<section style="margin: 12px 0 16px; overflow-x: auto; -webkit-overflow-scrolling: touch;"><table style="width: 100%; border-collapse: collapse; border-spacing: 0; font-size: 12.5px;">{rows_html}</table></section>"##
        ))
    }

    fn render_link(&mut self, el: ElementRef) -> Result<String> {
        let href = el.value().attr("href").unwrap_or("");
        let plain_text = el.text().collect::<String>();
        let inner = self.render_children(el)?;
        let t = self.t().clone();

        match self.cfg.decide_link(href, &self.post_permalink) {
            LinkDecision::InternalAnchor => Ok(inner),
            LinkDecision::Clickable(url) => {
                self.wechat_links.push(WechatLinkRecord {
                    text: plain_text.trim().to_string(),
                    url: url.clone(),
                });
                Ok(format!(
                    r##"<a href="{url}" style="color: {accent}; text-decoration: none; border-bottom: 1px solid {accent};">{inner}</a>"##,
                    url = escape_attr(&url),
                    accent = t.accent
                ))
            }
            LinkDecision::Footnote { url, replaced_from } => {
                if let Some(orig) = replaced_from {
                    self.replaced_links.push(ReplacedLinkRecord {
                        text: plain_text.trim().to_string(),
                        from_url: orig,
                        to_url: url.clone(),
                    });
                }
                let idx = self.add_footnote(&plain_text, &url);
                Ok(format!(
                    r##"<span style="color: {accent}; border-bottom: 1px solid #9fd4bc;">{inner}</span><sup style="color: {accent}; font-size: 11px; margin-left: 1px;">[{idx}]</sup>"##,
                    accent = t.accent
                ))
            }
            LinkDecision::Dropped { original_url, reason } => {
                self.dropped_links.push(DroppedLinkRecord {
                    text: plain_text.trim().to_string(),
                    original_url,
                    reason,
                });
                // Clean plain text, no broken link or dead superscript
                Ok(inner)
            }
        }
    }
}

pub fn convert_zola_html(
    html_raw: &str,
    post_permalink: &str,
    cfg: &WechatConfig,
    media: &mut MediaManager,
    mermaid_js_abs: &Path,
    mermaid_theme_js_abs: &Path,
    work_dir: &Path,
) -> Result<RenderOutput> {
    let doc = Html::parse_document(html_raw);
    let title_sel = Selector::parse("h1.article-title").unwrap();
    let desc_sel = Selector::parse(r#"meta[name="description"]"#).unwrap();
    let body_sel = Selector::parse("div.article-body").unwrap();

    let title = doc
        .select(&title_sel)
        .next()
        .map(|e| e.text().collect::<String>().trim().to_string())
        .unwrap_or_else(|| "Untitled".to_string());

    let summary = doc
        .select(&desc_sel)
        .next()
        .and_then(|e| e.value().attr("content"))
        .unwrap_or("")
        .trim()
        .to_string();

    let body_el = doc
        .select(&body_sel)
        .next()
        .ok_or_else(|| anyhow!("Could not find <div class=\"article-body\"> in Zola HTML"))?;

    let mut ctx = RenderCtx {
        cfg,
        media,
        post_permalink: post_permalink.to_string(),
        mermaid_js_abs,
        mermaid_theme_js_abs,
        work_dir,
        footnotes: Vec::new(),
        dropped_links: Vec::new(),
        replaced_links: Vec::new(),
        wechat_links: Vec::new(),
        has_audio: false,
        has_interactive: false,
        mermaid_count: 0,
        in_table_cell: false,
    };

    let mut body_html = ctx.render_children(body_el)?;

    // Reorder footnotes if pinned URLs are configured, then resolve all in-body `[idx]` placeholders.
    if !ctx.footnotes.is_empty() {
        let mut reordered: Vec<Footnote> = Vec::with_capacity(ctx.footnotes.len());
        let mut used = vec![false; ctx.footnotes.len()];

        for pin_raw in &cfg.links.pin {
            let pin_norm = pin_raw.trim().trim_end_matches('/');
            if pin_norm.is_empty() {
                continue;
            }
            for (i, f) in ctx.footnotes.iter().enumerate() {
                if !used[i] && f.url.trim().trim_end_matches('/') == pin_norm {
                    used[i] = true;
                    reordered.push(f.clone());
                }
            }
        }
        for (i, f) in ctx.footnotes.iter().enumerate() {
            if !used[i] {
                reordered.push(f.clone());
            }
        }

        for (pos, f) in reordered.iter_mut().enumerate() {
            let old_id = f.index;
            let new_idx = pos + 1;
            f.index = new_idx;
            body_html = body_html.replace(&format!("@@WX_FN_{old_id}@@"), &new_idx.to_string());
        }
        ctx.footnotes = reordered;
    }

    // Append quiet "Read Original" hint (customizable via read_more_note when read_more_url is overridden)
    let custom_read_more_is_external = cfg
        .links
        .read_more_url
        .as_deref()
        .map(|s| {
            let trimmed = s.trim();
            !trimmed.is_empty()
                && trimmed.trim_end_matches('/') != post_permalink.trim_end_matches('/')
        })
        .unwrap_or(false);

    if let Some(custom_note) = &cfg.links.read_more_note {
        let trimmed = custom_note.trim();
        if !trimmed.is_empty() {
            let note_html = escape_html(trimmed)
                .replace("「阅读原文」", "「<strong>阅读原文</strong>」");
            body_html.push_str(&format!(
                r##"<section style="margin: 24px 0 16px; padding: 12px 14px; background: {surface}; border: 1px solid {border}; border-radius: 8px; font-size: 13px; line-height: 1.65; color: {muted};">&#128279; {note_html}</section>"##,
                surface = cfg.theme.surface,
                border = cfg.theme.border,
                muted = cfg.theme.muted
            ));
        }
    } else if !custom_read_more_is_external && (ctx.has_audio || ctx.has_interactive) {
        let note_text = match (ctx.has_audio, ctx.has_interactive) {
            (true, true) => "本文还包含逐词点播音频与交互演示，欢迎点击文末「<strong>阅读原文</strong>」访问博客原页获得完整体验。",
            (true, false) => "如需逐词点播音频或体验深色模式排版，欢迎点击文末「<strong>阅读原文</strong>」访问博客原页。",
            (false, true) => "本文包含交互式演示组件，受限于公众号排版能力无法完整呈现，欢迎点击文末「<strong>阅读原文</strong>」访问博客原页体验。",
            (false, false) => "",
        };
        body_html.push_str(&format!(
            r##"<section style="margin: 24px 0 16px; padding: 12px 14px; background: {surface}; border: 1px solid {border}; border-radius: 8px; font-size: 13px; line-height: 1.65; color: {muted};">&#128279; {note_text}</section>"##,
            surface = cfg.theme.surface,
            border = cfg.theme.border,
            muted = cfg.theme.muted
        ));
    }

    // If "Read Original" was pointed elsewhere (e.g. Bilibili video), still keep the blog URL in references.
    if custom_read_more_is_external
        && !ctx
            .footnotes
            .iter()
            .any(|f| f.url.trim_end_matches('/') == post_permalink.trim_end_matches('/'))
    {
        let next_idx = ctx.footnotes.len() + 1;
        let label = if ctx.has_audio || ctx.has_interactive {
            "博客原页（含逐词点播音频与深色排版）"
        } else {
            "博客原页"
        };
        ctx.footnotes.push(Footnote {
            index: next_idx,
            label: label.to_string(),
            url: post_permalink.to_string(),
        });
    }

    // Append deduplicated reference links section
    if !ctx.footnotes.is_empty() {
        let mut fn_items = String::new();
        for f in &ctx.footnotes {
            let label_part = if f.label.is_empty() {
                String::new()
            } else {
                format!("{}：", escape_html(&f.label))
            };
            fn_items.push_str(&format!(
                r##"<p style="margin: 0 0 6px; font-size: 12.5px; line-height: 1.6; color: {muted}; word-break: break-all;"><span style="color: {accent}; font-weight: 600;">[{idx}]</span> {label_part}{url}</p>"##,
                muted = cfg.theme.muted,
                accent = cfg.theme.accent,
                idx = f.index,
                label_part = label_part,
                url = escape_html(&f.url)
            ));
        }
        body_html.push_str(&format!(
            r##"<section style="margin: 26px 0 8px; padding-top: 14px; border-top: 1px solid {border};"><p style="margin: 0 0 10px; font-size: 13.5px; font-weight: 700; color: {ink};">参考链接</p>{fn_items}</section>"##,
            border = cfg.theme.border,
            ink = cfg.theme.ink
        ));
    }

    let wrapped = format!(
        r##"<section style="font-family: -apple-system, BlinkMacSystemFont, 'PingFang SC', 'Hiragino Sans GB', 'Microsoft YaHei', sans-serif; font-size: 15px; line-height: 1.8; color: {ink}; letter-spacing: 0.02em;">{body_html}</section>"##,
        ink = cfg.theme.ink
    );

    Ok(RenderOutput {
        title,
        summary,
        article_html: wrapped,
        footnotes: ctx.footnotes,
        dropped_links: ctx.dropped_links,
        replaced_links: ctx.replaced_links,
        wechat_links: ctx.wechat_links,
        has_audio: ctx.has_audio,
        has_interactive: ctx.has_interactive,
        mermaid_count: ctx.mermaid_count,
    })
}

/// Preserves Zola Giallo's inline-styled `<span>` tokens while stripping classes,
/// and converts newlines/indentation to explicit `<br />` + `&nbsp;` so WeChat Official Account
/// never collapses line breaks or indentation on paste.
fn extract_giallo_inline_html(code_el: ElementRef) -> String {
    let mut out = String::new();
    let mut at_line_start = true;
    for node in code_el.children() {
        render_giallo_node(node, &mut out, &mut at_line_start);
    }
    out
}

fn render_giallo_node(node: ego_tree::NodeRef<Node>, out: &mut String, at_line_start: &mut bool) {
    match node.value() {
        Node::Text(t) => out.push_str(&format_wechat_code_text(t, at_line_start)),
        Node::Element(e) => {
            if e.name() == "span" {
                let style = e.attr("style");
                if let Some(st) = style {
                    out.push_str(&format!(r#"<span style="{}">"#, escape_attr(st)));
                    for c in node.children() {
                        render_giallo_node(c, out, at_line_start);
                    }
                    out.push_str("</span>");
                } else {
                    for c in node.children() {
                        render_giallo_node(c, out, at_line_start);
                    }
                }
            } else {
                for c in node.children() {
                    render_giallo_node(c, out, at_line_start);
                }
            }
        }
        _ => {}
    }
}

fn format_wechat_code_text(raw: &str, at_line_start: &mut bool) -> String {
    let normalized = raw.replace("\r\n", "\n");
    let chars: Vec<char> = normalized.chars().collect();
    let mut out = String::with_capacity(normalized.len() * 2);
    for (i, &ch) in chars.iter().enumerate() {
        match ch {
            '\n' => {
                out.push_str("<br />");
                *at_line_start = true;
            }
            '\t' => {
                out.push_str("&nbsp;&nbsp;");
            }
            ' ' => {
                let next_is_space = chars.get(i + 1) == Some(&' ');
                if *at_line_start || next_is_space {
                    out.push_str("&nbsp;");
                } else {
                    out.push(' ');
                }
            }
            '&' => {
                out.push_str("&amp;");
                *at_line_start = false;
            }
            '<' => {
                out.push_str("&lt;");
                *at_line_start = false;
            }
            '>' => {
                out.push_str("&gt;");
                *at_line_start = false;
            }
            other => {
                out.push(other);
                *at_line_start = false;
            }
        }
    }
    out
}

fn extract_bv_code(url: &str) -> Option<String> {
    let idx = url.find("BV")?;
    let rest = &url[idx..];
    let code: String = rest
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric())
        .collect();
    if code.len() >= 10 {
        Some(code)
    } else {
        None
    }
}

pub fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub fn escape_attr(s: &str) -> String {
    escape_html(s).replace('"', "&quot;")
}
