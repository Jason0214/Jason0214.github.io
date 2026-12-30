mod config;
mod media;
mod mermaid;
mod preview;
mod render;

use anyhow::{anyhow, Context, Result};
use clap::Parser;
use config::WechatConfig;
use media::MediaManager;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Parser, Debug)]
#[command(
    name = "wechat-export",
    about = "Convert a Zola-rendered blog post into a WeChat Official Account ready HTML + asset bundle"
)]
struct Cli {
    /// Post directory name under content/ (e.g. `2026-12-05-customize-video-editing-flow`) or URL slug (`customize-video-editing-flow`)
    post: String,

    /// Path to repo root (defaults to current working directory)
    #[arg(long, default_value = ".")]
    repo: PathBuf,

    /// Path to site contract config (relative to repo root if not absolute)
    #[arg(long, default_value = "wechat.toml")]
    config: PathBuf,

    /// Optional per-post TOML file with `[replacements]` mapping YouTube/external URLs to Bilibili or ""
    #[arg(long)]
    links_map: Option<PathBuf>,

    /// Optional pre-built Zola output directory (if omitted, runs `zola build --drafts` into a temp dir)
    #[arg(long)]
    built_dir: Option<PathBuf>,

    /// Optional custom cover image path (relative to post content dir)
    #[arg(long)]
    cover: Option<String>,

    /// Optional URL(s) to pin at the top of the footnotes reference list (repeatable, in order)
    #[arg(long = "pin-link")]
    pin_links: Vec<String>,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let repo = fs::canonicalize(&cli.repo)
        .with_context(|| format!("Invalid repo path {}", cli.repo.display()))?;

    let cfg_path = if cli.config.is_absolute() {
        cli.config.clone()
    } else {
        repo.join(&cli.config)
    };
    let mut cfg = WechatConfig::load(&cfg_path)?;

    if let Some(map_path) = &cli.links_map {
        let abs = if map_path.is_absolute() {
            map_path.clone()
        } else {
            repo.join(map_path)
        };
        cfg.merge_links_map(&abs)?;
    }

    if !cli.pin_links.is_empty() {
        let mut combined = cli.pin_links.clone();
        combined.extend(cfg.links.pin);
        cfg.links.pin = combined;
    }

    let (content_dir, slug) = resolve_post_dir_and_slug(&repo, &cli.post)?;

    let export_root = repo.join(&cfg.site.output_dir).join(&slug);
    if export_root.exists() {
        fs::remove_dir_all(&export_root)?;
    }
    fs::create_dir_all(&export_root)?;

    let work_dir = export_root.join(".work");
    fs::create_dir_all(&work_dir)?;

    // Step 1: Obtain Zola-rendered HTML (consume Zola output directly!)
    let built_root = if let Some(dir) = cli.built_dir {
        dir
    } else {
        let tmp_zola = work_dir.join("zola-site");
        let output = Command::new("zola")
            .current_dir(&repo)
            .args([
                "build",
                "--drafts",
                "--force",
                "--output-dir",
                tmp_zola.to_str().unwrap(),
            ])
            .output()
            .context("Failed to invoke `zola build --drafts`")?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(anyhow!("`zola build --drafts` failed:\n{stderr}"));
        }
        tmp_zola
    };

    let html_path = built_root.join("zh").join(&slug).join("index.html");
    if !html_path.exists() {
        return Err(anyhow!(
            "Built Chinese post HTML not found at {} (WeChat export only supports Chinese `index.zh.md` posts; check slug '{}')",
            html_path.display(),
            slug
        ));
    }
    let html_raw = fs::read_to_string(&html_path)?;

    let post_permalink = format!("{}/zh/{}/", cfg.site.base_url.trim_end_matches('/'), slug);
    let mut media = MediaManager::new(
        content_dir.clone(),
        &export_root,
        post_permalink.clone(),
    )?;

    if let Some(cover_rel) = &cli.cover {
        let cover_src = content_dir.join(cover_rel);
        if cover_src.exists() {
            media.cover_file = Some(media.generate_cover(&cover_src)?);
        }
    }

    let mermaid_js_abs = repo.join(&cfg.site.mermaid_js);
    let mermaid_theme_js_abs = repo.join(&cfg.site.mermaid_theme_js);

    let rendered = render::convert_zola_html(
        &html_raw,
        &post_permalink,
        &cfg,
        &mut media,
        &mermaid_js_abs,
        &mermaid_theme_js_abs,
        &work_dir,
    )?;

    let read_more_url = cfg
        .links
        .read_more_url
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&post_permalink)
        .to_string();

    let report = preview::write_bundle(
        &export_root,
        &slug,
        &cfg.site.blog_name,
        &read_more_url,
        media.cover_file.clone(),
        media.images.clone(),
        media.audios.clone(),
        &rendered,
    )?;

    let _ = fs::remove_dir_all(&work_dir);

    println!("WeChat export complete!");
    println!("  Post:        {}", report.title);
    println!("  Slug:        {}", report.slug);
    println!("  Preview:     {}", export_root.join("preview.html").display());
    println!("  HTML frag:   {}", export_root.join("article.html").display());
    println!("  Report JSON: {}", export_root.join("report.json").display());
    println!(
        "  Assets:      {} images ({} Mermaid PNGs), {} audios, {} footnotes",
        report.image_count, report.mermaid_count, report.audio_count, report.footnotes.len()
    );
    if !report.replaced_links.is_empty() {
        println!("  Replaced {} link(s):", report.replaced_links.len());
        for r in &report.replaced_links {
            println!("    - [{}] {} -> {}", r.text, r.from_url, r.to_url);
        }
    }
    if !report.dropped_links.is_empty() {
        println!(
            "  Dropped {} blocked-domain link(s) (check if Bilibili equivalent exists):",
            report.dropped_links.len()
        );
        for d in &report.dropped_links {
            println!("    - [{}] {}", d.text, d.original_url);
        }
    }

    Ok(())
}

fn has_zh_markdown(dir: &Path) -> bool {
    dir.join("index.zh.md").exists()
}

fn resolve_post_dir_and_slug(repo: &Path, input: &str) -> Result<(PathBuf, String)> {
    let trimmed = input
        .trim_end_matches('/')
        .trim_end_matches("/index.zh.md")
        .trim_end_matches("/index.md")
        .trim_start_matches("content/");

    let content_root = repo.join("content");
    let direct = content_root.join(trimmed);
    if direct.is_dir() && has_zh_markdown(&direct) {
        let slug = strip_date_prefix(trimmed);
        return Ok((direct, slug));
    }

    // Search content/ for a folder ending with `-<slug>` or matching `<slug>`
    for entry in fs::read_dir(&content_root)? {
        let entry = entry?;
        if !entry.path().is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if strip_date_prefix(&name) == trimmed && has_zh_markdown(&entry.path()) {
            return Ok((entry.path(), trimmed.to_string()));
        }
    }

    Err(anyhow!(
        "Could not locate Chinese blog post (`index.zh.md`) for '{}' under {}",
        input,
        content_root.display()
    ))
}

fn strip_date_prefix(folder: &str) -> String {
    // Strip leading YYYY-MM-DD- if present (matches Zola's default slug behavior)
    let bytes = folder.as_bytes();
    if bytes.len() > 11
        && bytes[0..4].iter().all(|b| b.is_ascii_digit())
        && bytes[4] == b'-'
        && bytes[5..7].iter().all(|b| b.is_ascii_digit())
        && bytes[7] == b'-'
        && bytes[8..10].iter().all(|b| b.is_ascii_digit())
        && bytes[10] == b'-'
    {
        folder[11..].to_string()
    } else {
        folder.to_string()
    }
}
