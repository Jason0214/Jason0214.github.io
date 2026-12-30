use anyhow::{anyhow, Context, Result};
use image::{GenericImageView, Rgba};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub fn find_chrome() -> Option<PathBuf> {
    let candidates = [
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
        "/Applications/Chromium.app/Contents/MacOS/Chromium",
        "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge",
        "/usr/bin/google-chrome",
        "/usr/bin/chromium",
        "/usr/bin/chromium-browser",
    ];
    for c in candidates {
        let p = Path::new(c);
        if p.exists() {
            return Some(p.to_path_buf());
        }
    }
    None
}

/// Renders a Mermaid diagram source to a crisp @2x light-theme PNG using
/// the repo's vendored mermaid-minimal.min.js + shared mermaid-theme.js via headless Chrome.
pub fn render_mermaid_to_png(
    source: &str,
    mermaid_js_abs: &Path,
    mermaid_theme_js_abs: &Path,
    out_png: &Path,
    work_dir: &Path,
    idx: usize,
) -> Result<()> {
    let chrome = find_chrome()
        .ok_or_else(|| anyhow!("Google Chrome / Chromium not found for headless Mermaid rendering"))?;

    let escaped_src = serde_json::to_string(source)?;
    let mermaid_url = format!("file://{}", mermaid_js_abs.display());
    let theme_url = format!("file://{}", mermaid_theme_js_abs.display());

    // Render on a clean #ffffff canvas so WeChat displays razor-sharp edges without dark/alpha glitches.
    let harness_html = format!(
        r##"<!DOCTYPE html>
<html lang="zh-CN">
<head>
<meta charset="utf-8">
<style>
  html, body {{
    margin: 0;
    padding: 0;
    background: #ffffff;
    overflow: visible;
    zoom: 2;
  }}
  #wrap {{
    display: inline-block;
    padding: 24px 28px;
    background: #ffffff;
    max-width: 1120px;
  }}
  #wrap svg {{
    display: block;
    max-width: none !important;
    height: auto !important;
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", "PingFang SC", "Hiragino Sans GB", sans-serif;
  }}
  #wrap .flowchartTitleText {{
    fill: #64748b !important;
    font-size: 13px !important;
  }}
</style>
<script src="{mermaid_url}"></script>
<script src="{theme_url}"></script>
</head>
<body>
<div id="wrap"><div id="target"></div></div>
<script>
(async function () {{
  const mermaid = window.mermaidMinimal && (window.mermaidMinimal.default || window.mermaidMinimal);
  const cfg = window.BlogMermaidTheme.getThemeConfig("light");
  cfg.themeVariables.background = "#ffffff";
  mermaid.initialize(cfg);
  const src = {escaped_src};
  try {{
    const res = await mermaid.render("mmd-wx-{idx}", src);
    document.getElementById("target").innerHTML = res.svg;
    document.title = "MERMAID_OK";
  }} catch (e) {{
    document.getElementById("target").textContent = "Mermaid render error: " + e;
    document.title = "MERMAID_ERR";
  }}
}})();
</script>
</body>
</html>"##
    );

    let harness_path = work_dir.join(format!("mermaid_harness_{idx}.html"));
    let raw_shot = work_dir.join(format!("mermaid_raw_{idx}.png"));
    let chrome_profile = work_dir.join(format!("chrome_profile_{idx}"));
    fs::create_dir_all(&chrome_profile)?;
    fs::write(&harness_path, harness_html)?;

    // Tall viewport so vertical flowcharts never clip; we auto-crop whitespace right after.
    let status = Command::new(&chrome)
        .args([
            "--headless=new",
            "--disable-gpu",
            "--no-sandbox",
            "--disable-crash-reporter",
            "--no-first-run",
            "--hide-scrollbars",
            "--force-device-scale-factor=1",
            "--window-size=2200,5200",
            "--virtual-time-budget=4500",
        ])
        .arg(format!("--user-data-dir={}", chrome_profile.display()))
        .arg(format!("--screenshot={}", raw_shot.display()))
        .arg(format!("file://{}", harness_path.display()))
        .output()
        .with_context(|| format!("Failed to launch Chrome at {}", chrome.display()))?;

    let _ = fs::remove_dir_all(&chrome_profile);

    if !status.status.success() || !raw_shot.exists() {
        let stderr = String::from_utf8_lossy(&status.stderr);
        return Err(anyhow!(
            "Chrome headless Mermaid screenshot failed (status {:?}): {}",
            status.status.code(),
            stderr
        ));
    }

    auto_trim_white(&raw_shot, out_png, 24)?;
    let _ = fs::remove_file(&raw_shot);
    let _ = fs::remove_file(&harness_path);
    Ok(())
}

/// Renders an inline editorial `<svg>` diagram (`{{ <diagram /> }}`) to a crisp @2x light-theme PNG.
pub fn render_svg_to_png(
    svg_html: &str,
    out_png: &Path,
    work_dir: &Path,
    idx: usize,
) -> Result<()> {
    let chrome = find_chrome()
        .ok_or_else(|| anyhow!("Google Chrome / Chromium not found for headless SVG rendering"))?;

    let harness_html = format!(
        r##"<!DOCTYPE html>
<html lang="zh-Hans">
<head>
<meta charset="utf-8">
<style>
  html, body {{
    margin: 0;
    padding: 0;
    background: #ffffff;
    overflow: visible;
    zoom: 2;
  }}
  #wrap {{
    display: inline-block;
    padding: 16px;
    background: #ffffff;
  }}
  #wrap svg {{
    display: block;
    max-width: none !important;
    height: auto !important;
  }}
</style>
</head>
<body>
<div id="wrap">{svg_html}</div>
</body>
</html>"##
    );

    let harness_path = work_dir.join(format!("diagram_harness_{idx}.html"));
    let raw_shot = work_dir.join(format!("diagram_raw_{idx}.png"));
    let chrome_profile = work_dir.join(format!("chrome_diag_profile_{idx}"));
    fs::create_dir_all(&chrome_profile)?;
    fs::write(&harness_path, harness_html)?;

    let status = Command::new(&chrome)
        .args([
            "--headless=new",
            "--disable-gpu",
            "--no-sandbox",
            "--disable-crash-reporter",
            "--no-first-run",
            "--hide-scrollbars",
            "--force-device-scale-factor=1",
            "--window-size=2200,3200",
            "--virtual-time-budget=2000",
        ])
        .arg(format!("--user-data-dir={}", chrome_profile.display()))
        .arg(format!("--screenshot={}", raw_shot.display()))
        .arg(format!("file://{}", harness_path.display()))
        .output()
        .with_context(|| format!("Failed to launch Chrome at {}", chrome.display()))?;

    let _ = fs::remove_dir_all(&chrome_profile);

    if !status.status.success() || !raw_shot.exists() {
        let stderr = String::from_utf8_lossy(&status.stderr);
        return Err(anyhow!(
            "Chrome headless SVG screenshot failed (status {:?}): {}",
            status.status.code(),
            stderr
        ));
    }

    auto_trim_white(&raw_shot, out_png, 20)?;
    let _ = fs::remove_file(&raw_shot);
    let _ = fs::remove_file(&harness_path);
    Ok(())
}

/// Trims pure-white margins from a rendered screenshot while keeping a uniform white padding.
fn auto_trim_white(src_path: &Path, dst_path: &Path, pad: u32) -> Result<()> {
    let img = image::open(src_path)
        .with_context(|| format!("Failed to open raw Mermaid screenshot {}", src_path.display()))?;
    let (w, h) = img.dimensions();

    let is_bg = |p: Rgba<u8>| p[0] >= 252 && p[1] >= 252 && p[2] >= 252;

    let mut min_x = w;
    let mut min_y = h;
    let mut max_x = 0u32;
    let mut max_y = 0u32;
    let mut found = false;

    for y in 0..h {
        for x in 0..w {
            if !is_bg(img.get_pixel(x, y)) {
                found = true;
                if x < min_x { min_x = x; }
                if y < min_y { min_y = y; }
                if x > max_x { max_x = x; }
                if y > max_y { max_y = y; }
            }
        }
    }

    if !found {
        fs::copy(src_path, dst_path)?;
        return Ok(());
    }

    let x0 = min_x.saturating_sub(pad);
    let y0 = min_y.saturating_sub(pad);
    let x1 = (max_x + 1 + pad).min(w);
    let y1 = (max_y + 1 + pad).min(h);

    let cropped = img.crop_imm(x0, y0, x1 - x0, y1 - y0);
    cropped
        .save(dst_path)
        .with_context(|| format!("Failed to save trimmed Mermaid PNG {}", dst_path.display()))?;
    Ok(())
}
