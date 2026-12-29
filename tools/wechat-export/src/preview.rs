use crate::config::{DroppedLinkRecord, ReplacedLinkRecord};
use crate::media::{ExportedAudio, ExportedImage};
use crate::render::{escape_attr, escape_html, Footnote, RenderOutput, WechatLinkRecord};
use anyhow::Result;
use serde::Serialize;
use std::fs;
use std::path::Path;

#[derive(Debug, Serialize)]
pub struct ExportReport {
    pub slug: String,
    pub blog_name: String,
    pub title: String,
    pub summary: String,
    pub post_permalink: String,
    pub cover_file: Option<String>,
    pub image_count: usize,
    pub mermaid_count: usize,
    pub audio_count: usize,
    pub has_audio: bool,
    pub has_interactive: bool,
    pub images: Vec<ExportedImage>,
    pub audios: Vec<ExportedAudio>,
    pub footnotes: Vec<Footnote>,
    pub dropped_links: Vec<DroppedLinkRecord>,
    pub replaced_links: Vec<ReplacedLinkRecord>,
    pub wechat_links: Vec<WechatLinkRecord>,
}

pub fn write_bundle(
    export_dir: &Path,
    slug: &str,
    blog_name: &str,
    post_permalink: &str,
    cover_file: Option<String>,
    images: Vec<ExportedImage>,
    audios: Vec<ExportedAudio>,
    out: &RenderOutput,
) -> Result<ExportReport> {
    fs::write(export_dir.join("article.html"), &out.article_html)?;

    let report = ExportReport {
        slug: slug.to_string(),
        blog_name: blog_name.to_string(),
        title: out.title.clone(),
        summary: out.summary.clone(),
        post_permalink: post_permalink.to_string(),
        cover_file: cover_file.clone(),
        image_count: images.len(),
        mermaid_count: out.mermaid_count,
        audio_count: audios.len(),
        has_audio: out.has_audio,
        has_interactive: out.has_interactive,
        images,
        audios,
        footnotes: out.footnotes.clone(),
        dropped_links: out.dropped_links.clone(),
        replaced_links: out.replaced_links.clone(),
        wechat_links: out.wechat_links.clone(),
    };

    let report_json = serde_json::to_string_pretty(&report)?;
    fs::write(export_dir.join("report.json"), &report_json)?;

    let preview_html = build_preview_html(export_dir, &report, &out.article_html);
    fs::write(export_dir.join("preview.html"), preview_html)?;

    Ok(report)
}

fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity((input.len() + 2) / 3 * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3f) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3f) as usize] as char);
        out.push(if chunk.len() > 1 { TABLE[((triple >> 6) & 0x3f) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { TABLE[(triple & 0x3f) as usize] as char } else { '=' });
    }
    out
}

fn build_preview_html(export_dir: &Path, report: &ExportReport, article_html: &str) -> String {
    // Render local image files inside preview.html so the preview works reliably offline/locally,
    // while keeping GitHub Pages URLs + visible insertion cues for local generated PNGs in the WeChat copy payload.
    let mut preview_article_html = article_html.to_string();
    let mut copy_payload_html = article_html.to_string();
    for im in &report.images {
        if im.html_src != im.exported_file {
            let from = format!(r#"src="{}""#, escape_attr(&im.html_src));
            let to = format!(r#"src="{}""#, escape_attr(&im.exported_file));
            preview_article_html = preview_article_html.replace(&from, &to);
        }
        if im.is_generated {
            // WeChat strips local relative <img> paths on paste; replace with a clear dashed insertion cue
            // in the clipboard payload so the author sees exactly where to paste each generated PNG.
            let needle = format!(r#"<img src="{}""#, escape_attr(&im.html_src));
            if let Some(start) = copy_payload_html.find(&needle) {
                if let Some(rel_end) = copy_payload_html[start..].find("/>") {
                    let end = start + rel_end + 2;
                    let placeholder = format!(
                        r##"<section style="margin: 8px 0; padding: 10px 14px; background: #fffbeb; border: 1px dashed #d97706; border-radius: 6px; font-size: 13px; color: #92400e; text-align: left; line-height: 1.65;">&#128444; <strong>待补传生成图：{file}</strong>（{w}×{h}）<br /><span style="font-size: 12px; color: #78716c;">微信粘贴时无法抓取本地生成的 Mermaid/对比图。请回预览页右侧点「复制图片」后在此处 Cmd+V 粘贴，插完删掉本提示框即可。</span></section>"##,
                        file = escape_html(&im.exported_file),
                        w = im.width,
                        h = im.height
                    );
                    copy_payload_html.replace_range(start..end, &placeholder);
                }
            }
        }
    }

    let cover_block = if let Some(cov) = &report.cover_file {
        format!(
            r##"<div class="panel-card">
        <h3>封面图（2.35:1 · 900×383）</h3>
        <img src="{cov}" alt="Cover" style="width:100%;border-radius:6px;border:1px solid #e5e7eb;display:block;" />
        <p class="hint">文件：<code>{cov}</code></p>
      </div>"##,
            cov = escape_attr(cov)
        )
    } else {
        String::new()
    };

    let dropped_block = if report.dropped_links.is_empty() {
        String::new()
    } else {
        let mut items = String::new();
        for d in &report.dropped_links {
            items.push_str(&format!(
                r##"<li><strong>{}</strong><br><code>{}</code><br><span class="muted">{}</span></li>"##,
                escape_html(&d.text),
                escape_html(&d.original_url),
                escape_html(&d.reason)
            ));
        }
        format!(
            r##"<div class="panel-card warn">
        <h3>已自动剥离的外链（{n} 处）</h3>
        <p class="hint">按规则未在公众号保留（如 YouTube）。如有 B 站对应视频/主页，可写入 <code>wechat.toml</code> 或 <code>--links-map</code> 重新导出。</p>
        <ul class="mini-list">{items}</ul>
      </div>"##,
            n = report.dropped_links.len()
        )
    };

    let replaced_block = if report.replaced_links.is_empty() {
        String::new()
    } else {
        let mut items = String::new();
        for r in &report.replaced_links {
            items.push_str(&format!(
                r##"<li><strong>{}</strong><br><span class="muted">{}</span> &rarr;<br><code>{}</code></li>"##,
                escape_html(&r.text),
                escape_html(&r.from_url),
                escape_html(&r.to_url)
            ));
        }
        format!(
            r##"<div class="panel-card ok">
        <h3>已替换为合规链接（{n} 处）</h3>
        <ul class="mini-list">{items}</ul>
      </div>"##,
            n = report.replaced_links.len()
        )
    };

    let mut img_rows = String::new();
    let mut gen_cards = String::new();
    let mut gen_count = 0usize;
    for im in &report.images {
        let tag = if im.is_generated { " [自动生成]" } else { "" };
        img_rows.push_str(&format!(
            r##"<li><code>{}</code> ({}×{}){}</li>"##,
            escape_html(&im.exported_file),
            im.width,
            im.height,
            tag
        ));
        if im.is_generated {
            gen_count += 1;
            let abs = export_dir.join(&im.exported_file);
            let copy_btn = if im.exported_file.ends_with(".png") {
                if let Ok(bytes) = fs::read(&abs) {
                    let b64 = base64_encode(&bytes);
                    format!(
                        r##"<button class="btn-sub" data-copy-png="{b64}">复制图片</button>"##
                    )
                } else {
                    String::new()
                }
            } else {
                String::new()
            };
            gen_cards.push_str(&format!(
                r##"<div style="margin-top:10px;padding:10px;background:#fff;border:1px solid #f59e0b55;border-radius:8px;">
                  <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;margin-bottom:6px;">
                    <div style="font-size:12.5px;font-weight:600;color:#1f2937;"><code>{file}</code> <span class="muted">({w}×{h})</span></div>
                    {copy_btn}
                  </div>
                  <img src="{file_attr}" alt="{file_attr}" style="width:100%;max-height:160px;object-fit:contain;background:#f8fafc;border:1px solid #e5e7eb;border-radius:4px;display:block;" />
                </div>"##,
                file = escape_html(&im.exported_file),
                file_attr = escape_attr(&im.exported_file),
                w = im.width,
                h = im.height,
                copy_btn = copy_btn
            ));
        }
    }

    let generated_img_block = if gen_count == 0 {
        String::new()
    } else {
        format!(
            r##"<div class="panel-card warn">
        <h3>待手动补传生成图（{gen_count} 张 · Mermaid / 对比图）</h3>
        <p class="hint">这些图由本地渲染生成、不在 GitHub Pages 上，粘贴正文时公众号会留出黄色虚线提示框。点下方「复制图片」，切回公众号选中提示框按 <code>Cmd+V</code> 即可直接上传。</p>
        {gen_cards}
      </div>"##
        )
    };

    let audio_block = if report.audios.is_empty() {
        String::new()
    } else {
        let mut rows = String::new();
        for a in &report.audios {
            let badge = if a.is_merged { " [已自动合并连读]" } else { "" };
            rows.push_str(&format!(
                r##"<div style="margin-top:10px;padding:10px;background:#f8fafc;border:1px solid #e5e7eb;border-radius:8px;">
                  <div style="font-size:12.5px;font-weight:600;color:#1f2937;margin-bottom:4px;">{idx}. {label}{badge} <span class="muted">({dur:.1}s)</span></div>
                  <div style="margin-bottom:6px;"><code>{file}</code></div>
                  <audio controls preload="metadata" src="{file_attr}" style="width:100%;height:34px;"></audio>
                </div>"##,
                idx = a.index,
                label = escape_html(&a.label),
                badge = badge,
                dur = a.duration_s,
                file = escape_html(&a.exported_file),
                file_attr = escape_attr(&a.exported_file)
            ));
        }
        format!(
            r##"<div class="panel-card ok">
        <h3>微信原生可上传音频（{n} 条 · WAV）</h3>
        <p class="hint">已用 macOS <code>afconvert</code> 转为微信支持上传的 16-bit 44.1kHz 单声道 <code>.wav</code>（表格多段发音已自动按序拼接并加 1.2 秒停顿）。去公众号后台对应位置点「音频」上传插入，再删掉绿色虚线提示框即可。</p>
        {rows}
      </div>"##,
            n = report.audios.len()
        )
    };

    format!(
        r##"<!DOCTYPE html>
<html lang="zh-CN">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>公众号预览 — {title}</title>
<style>
  * {{ box-sizing: border-box; }}
  body {{
    margin: 0;
    background: #eef1f5;
    color: #1f2937;
    font-family: -apple-system, BlinkMacSystemFont, "PingFang SC", "Hiragino Sans GB", sans-serif;
  }}
  .topbar {{
    position: sticky;
    top: 0;
    z-index: 20;
    background: #ffffff;
    border-bottom: 1px solid #e5e7eb;
    padding: 12px 24px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
  }}
  .topbar h1 {{
    margin: 0;
    font-size: 15px;
    font-weight: 700;
  }}
  .topbar .meta {{
    font-size: 12px;
    color: #64748b;
  }}
  .btn-primary {{
    background: #2f9e6e;
    color: #fff;
    border: none;
    border-radius: 8px;
    padding: 9px 18px;
    font-size: 14px;
    font-weight: 600;
    cursor: pointer;
  }}
  .btn-primary:hover {{ background: #26865c; }}
  .btn-sub {{
    background: #f3f4f6;
    color: #1f2937;
    border: 1px solid #d1d5db;
    border-radius: 6px;
    padding: 5px 10px;
    font-size: 12px;
    cursor: pointer;
  }}
  .btn-sub:hover {{ background: #e5e7eb; }}
  .layout {{
    max-width: 1120px;
    margin: 24px auto;
    padding: 0 20px 48px;
    display: grid;
    grid-template-columns: 410px 1fr;
    gap: 24px;
    align-items: start;
  }}
  @media (max-width: 900px) {{
    .layout {{ grid-template-columns: 1fr; }}
  }}
  .phone-shell {{
    background: #ffffff;
    border-radius: 18px;
    border: 1px solid #d9e0e7;
    box-shadow: 0 10px 30px rgba(15, 23, 42, 0.08);
    overflow: hidden;
  }}
  .phone-bar {{
    background: #f8fafc;
    border-bottom: 1px solid #e5e7eb;
    padding: 10px 16px;
    font-size: 12px;
    color: #64748b;
    display: flex;
    justify-content: space-between;
  }}
  .phone-article {{
    padding: 20px 18px 32px;
  }}
  .wx-title {{
    margin: 0 0 10px;
    font-size: 20px;
    font-weight: 700;
    line-height: 1.4;
    color: #111827;
  }}
  .wx-byline {{
    margin: 0 0 20px;
    font-size: 12.5px;
    color: #9ca3af;
  }}
  .panel {{
    display: flex;
    flex-direction: column;
    gap: 14px;
  }}
  .panel-card {{
    background: #ffffff;
    border: 1px solid #e5e7eb;
    border-radius: 12px;
    padding: 16px;
  }}
  .panel-card.warn {{
    border-color: #f59e0b66;
    background: #fffbeb;
  }}
  .panel-card.ok {{
    border-color: #2f9e6e55;
    background: #f0fdf6;
  }}
  .panel-card h3 {{
    margin: 0 0 10px;
    font-size: 14px;
    font-weight: 700;
  }}
  .kv {{
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 10px;
    margin-bottom: 10px;
    font-size: 13px;
  }}
  .kv-val {{
    flex: 1;
    word-break: break-all;
    color: #374151;
  }}
  .hint {{
    margin: 6px 0 0;
    font-size: 12px;
    color: #64748b;
    line-height: 1.55;
  }}
  .muted {{ color: #64748b; font-size: 12px; }}
  .mini-list {{
    margin: 8px 0 0;
    padding-left: 18px;
    font-size: 12.5px;
    line-height: 1.6;
  }}
  .mini-list li {{ margin-bottom: 6px; }}
  .topbar code,
  .panel code {{
    font-family: Menlo, Consolas, monospace;
    font-size: 11.5px;
    background: #f1f5f9;
    padding: 1px 4px;
    border-radius: 3px;
  }}
  #toast {{
    position: fixed;
    bottom: 24px;
    right: 24px;
    background: #111827;
    color: #fff;
    padding: 10px 16px;
    border-radius: 8px;
    font-size: 13px;
    opacity: 0;
    pointer-events: none;
    transition: opacity 0.2s;
  }}
  #toast.show {{ opacity: 1; }}
</style>
</head>
<body>
  <div class="topbar">
    <div>
      <h1>微信公众号排版预览</h1>
      <div class="meta">图片 {img_n} 张（含 Mermaid {mmd_n} 张）· 脚注 {fn_n} 条</div>
    </div>
    <button class="btn-primary" id="copy-wechat">一键复制正文到微信公众号</button>
  </div>

  <div class="layout">
    <div class="phone-shell">
      <div class="phone-bar">
        <span>公众号文章预览（375px 手机视口）</span>
        <span>Lab Notebook</span>
      </div>
      <div class="phone-article">
        <h1 class="wx-title">{title}</h1>
        <div class="wx-byline">预览模式 · 粘贴到公众号时仅复制下方正文</div>
        <div id="wechat-content">{preview_article_html}</div>
        <template id="wechat-copy-payload">{copy_payload_html}</template>
      </div>
    </div>

    <div class="panel">
      <div class="panel-card">
        <h3>元数据一键复制</h3>
        <div class="kv">
          <div class="kv-val"><strong>标题：</strong>{title}</div>
          <button class="btn-sub" data-copy="{title_attr}">复制</button>
        </div>
        <div class="kv">
          <div class="kv-val"><strong>摘要：</strong>{summary}</div>
          <button class="btn-sub" data-copy="{summary_attr}">复制</button>
        </div>
        <div class="kv">
          <div class="kv-val"><strong>阅读原文：</strong><code>{permalink}</code></div>
          <button class="btn-sub" data-copy="{permalink_attr}">复制</button>
        </div>
      </div>

      {cover_block}
      {generated_img_block}
      {audio_block}
      {replaced_block}
      {dropped_block}

      <div class="panel-card">
        <h3>按序导出图片包（{img_n} 张）</h3>
        <p class="hint">正文原图已直链 GitHub Pages（粘贴时由公众号自动抓取）；标有 <code>[自动生成]</code> 的 Mermaid/对比图或抓取失败的图片，可直接从导出目录的 <code>images/</code> 按编号拖补。</p>
        <ul class="mini-list">{img_rows}</ul>
      </div>
    </div>
  </div>

  <div id="toast">已复制</div>

  <script>
    function showToast(msg) {{
      const el = document.getElementById("toast");
      el.textContent = msg;
      el.classList.add("show");
      setTimeout(() => el.classList.remove("show"), 2200);
    }}

    document.querySelectorAll("[data-copy]").forEach((btn) => {{
      btn.addEventListener("click", async () => {{
        const txt = btn.getAttribute("data-copy") || "";
        await navigator.clipboard.writeText(txt);
        showToast("已复制到剪贴板");
      }});
    }});

    document.querySelectorAll("[data-copy-png]").forEach((btn) => {{
      btn.addEventListener("click", async () => {{
        try {{
          const b64 = btn.getAttribute("data-copy-png") || "";
          const bin = atob(b64);
          const bytes = new Uint8Array(bin.length);
          for (let i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i);
          const blob = new Blob([bytes], {{ type: "image/png" }});
          await navigator.clipboard.write([new ClipboardItem({{ "image/png": blob }})]);
          showToast("已复制 PNG 图片！去公众号对应提示框 Cmd+V 即可");
        }} catch (err) {{
          console.error("Copy PNG failed:", err);
          showToast("浏览器限制了图片复制，请直接从 images/ 目录拖入公众号");
        }}
      }});
    }});

    document.getElementById("copy-wechat").addEventListener("click", async () => {{
      const previewNode = document.getElementById("wechat-content");
      const payloadTpl = document.getElementById("wechat-copy-payload");
      const html = payloadTpl ? payloadTpl.innerHTML : previewNode.innerHTML;
      const text = previewNode.innerText;
      try {{
        if (window.ClipboardItem && navigator.clipboard && navigator.clipboard.write) {{
          const item = new ClipboardItem({{
            "text/html": new Blob([html], {{ type: "text/html" }}),
            "text/plain": new Blob([text], {{ type: "text/plain" }})
          }});
          await navigator.clipboard.write([item]);
          showToast("已复制富文本！去公众号后台 Cmd+V 即可");
          return;
        }}
      }} catch (err) {{
        console.warn("ClipboardItem fallback:", err);
      }}
      const tmp = document.createElement("div");
      tmp.style.position = "fixed";
      tmp.style.left = "-99999px";
      tmp.innerHTML = html;
      document.body.appendChild(tmp);
      const range = document.createRange();
      range.selectNodeContents(tmp);
      const sel = window.getSelection();
      sel.removeAllRanges();
      sel.addRange(range);
      document.execCommand("copy");
      sel.removeAllRanges();
      document.body.removeChild(tmp);
      showToast("已复制富文本（兼容模式）！去公众号后台 Cmd+V 即可");
    }});
  </script>
</body>
</html>"##,
        title = escape_html(&report.title),
        title_attr = escape_attr(&report.title),
        summary = escape_html(&report.summary),
        summary_attr = escape_attr(&report.summary),
        permalink = escape_html(&report.post_permalink),
        permalink_attr = escape_attr(&report.post_permalink),
        img_n = report.image_count,
        mmd_n = report.mermaid_count,
        fn_n = report.footnotes.len()
    )
}
