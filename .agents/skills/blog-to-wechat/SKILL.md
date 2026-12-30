---
name: blog-to-wechat
description: >-
  Use this skill when converting or exporting a Zola blog post in this
  repository into a WeChat Official Account (微信公众号) article bundle using
  `tools/wechat-export`. Enforces WeChat-specific content adaptation rules
  (replace YouTube links with verified Bilibili equivalents or drop them,
  preserve WeChat internal links, render Mermaid diagrams to @2x PNG, degrade
  audio/interactive widgets cleanly) without modifying the source blog post.
---

# Blog to WeChat Official Account (`tools/wechat-export`)

Convert any **Chinese** post under `content/YYYY-MM-DD-slug/index.zh.md` into a WeChat Official Account ready HTML + asset bundle under `.wechat-export/<slug>/` by consuming Zola's compiled `/zh/<slug>/index.html` output directly (WeChat export is Chinese-only; it builds with `zola build --drafts` so Chinese drafts can also be previewed).

## Core Principles

1. **Never mutate the source blog post** (`content/*/index.zh.md`) just to satisfy WeChat limits (e.g. do not delete YouTube links or audio buttons from the blog itself). Keep all WeChat adaptations in `wechat.toml`, a per-post `--links-map`, or the exported bundle.
2. **Never leave YouTube links in WeChat output**:
   - Domestic WeChat readers cannot open `youtube.com` / `youtu.be`.
   - `tools/wechat-export` strips blocked domains by default and lists every dropped URL in `.wechat-export/<slug>/report.json` (`dropped_links`).
   - For each dropped YouTube creator or video URL:
     - **If an official Bilibili channel or exact corresponding Bilibili video exists**: verify the channel UID / BV ID first (never guess or fabricate BV IDs!), then map `youtube_url = "bilibili_url"` in `wechat.toml` (for reusable creator channels) or a per-post TOML file passed via `--links-map` (for one-off video links).
     - **If no Bilibili equivalent exists** (e.g. overseas-only YouTubers): **do not leave any link or footnote** — let the exporter render clean plain text (optionally add `youtube_url = ""` to silence the warning).
3. **Preserve `mp.weixin.qq.com` links**: WeChat natively allows clickable links to other WeChat Official Account articles. Keep them clickable and remind the author they can optionally swap them for native article cards in the WeChat editor.
4. **Audio & interactive components**: WeChat strips `<button class="audio-pill">` and interactive JS, and does not accept `.m4a` or allow audio inside table cells. The exporter automatically converts standalone clips to WeChat-uploadable `.wav` via macOS `afconvert`, merges multi-audio tables (e.g. pronunciation tables) into a single sequential `.wav` with 1.2s pauses, drops the redundant button column on mobile, places clear dashed insertion cues in the body, and adds `<audio controls>` players to `preview.html`.

## Workflow

### Step 1: Build the Rust CLI (if not already built or after changes)
```sh
cargo build --release --manifest-path tools/wechat-export/Cargo.toml
```

### Step 2: Run Initial Export (Discovery Pass)
Run against the target post (accepts either `2026-12-05-slug` or `slug`):
```sh
tools/wechat-export/target/release/wechat-export <slug>
```
*(Post images point directly to GitHub Pages URLs so WeChat auto-fetches them on paste; generated Mermaid/compare images stay local under `images/` and all post images are also copied there as an ordered backup pack.)*

### Step 3: Inspect `report.json` & Resolve Dropped YouTube Links
Read `.wechat-export/<slug>/report.json` and inspect `dropped_links`:
1. For each YouTube URL in `dropped_links`, check whether a verified Bilibili equivalent exists:
   - **Reusable creator channel** (e.g., Linksphotograph, 影视飓风): add verified mapping to `[links.replacements]` in `wechat.toml`.
   - **Single video** (e.g., a specific episode on Bilibili with verified BV ID), **pinned footnote ordering** (e.g., putting your featured video at `[1]`), or **custom「阅读原文」destination**: create a per-post TOML file (e.g., `.wechat-export/<slug>-links.toml`) with:
     ```toml
     read_more_url = "https://www.bilibili.com/video/BV..."
     read_more_note = "完整成片欢迎点击文末「阅读原文」直达观看。"

     pin = [
       "https://www.bilibili.com/video/BV...",
     ]

     [replacements]
     "https://www.youtube.com/watch?v=..." = "https://www.bilibili.com/video/BV..."
     ```
     *(You can also pass repeatable `--pin-link <url>` directly on the CLI.)*
   - **No Bilibili presence**: leave unmapped (or map to `""`) so the text stays clean with zero link and zero footnote.
2. Re-run `wechat-export` with `--links-map` if you added per-post replacements.

### Step 4: Visual Check & Handoff to Author
1. Verify all Mermaid PNGs in `.wechat-export/<slug>/images/` rendered crisply without clipping or text overflow (inspect via `read_file` on the generated PNGs!).
2. Verify `images/00-cover-2.35x1.jpg` crop looks balanced; if another image makes a better cover, re-run with `--cover <filename>`.
3. Hand the author:
   - Clickable link to `.wechat-export/<slug>/preview.html` (open in browser → click **「一键复制正文到微信公众号」** → paste in `mp.weixin.qq.com`).
   - Summary of replaced links (YouTube → Bilibili), intentionally dropped links (no Bilibili equivalent), cover image, and any images/audios that need attention.
