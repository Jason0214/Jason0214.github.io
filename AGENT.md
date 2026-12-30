# AGENT.md

Guidance for AI agents working in this Zola (pinned in `.zola-version`) personal blog (`https://jason0214.github.io`).

## Hard Rules
- Never read or write files outside this repository.
- Never read or manually edit `docs/` (generated solely by `zola build`).
- Keep it zero-Node / zero-npm and free of external CDNs (pure Zola, built-in Sass, vanilla HTML/CSS/JS, colocated assets).
- **Bilingual Review Gate**: For bilingual posts (`index.zh.md` + `index.md`), `index.zh.md` is the source of truth. Never set `draft: false` on `index.md` without explicit author approval or while any `review-en:` / `review_en_pending` marker remains (enforced by `.git/hooks/pre-push`). Never revert an already-published `index.md` back to `draft: true` during incremental syncs.

## Structure
- `.zola-version` — Pinned Zola version (installed via `./install_deps.sh`, enforced by `.git/hooks/pre-push`).
- `config.toml` — Zola site config (`default_language = "en"`, `[languages.zh]`, `compile_sass = true`, `taxonomies = tags`, `[markdown.highlighting]` with Giallo).
- `content/YYYY-MM-DD-slug/` — Blog post page bundles (`index.md` for English, `index.zh.md` for Chinese) + colocated shared assets (images, CSS, JS, standalone HTML). Strict language separation: `/` serves English (`index.md`), `/zh/` serves Chinese (`index.zh.md`); root `/` auto-redirects to `/zh/` on browser language preference (unless overridden via `localStorage("blog-lang")`), while bilingual pages show `#lang-toggle` without hijacking direct URLs.
- `templates/` — Custom Tera v2 templates and reusable components (`templates/components.html`: `stage`, `anim`, `equation`, `frame`, `compare`, `video_card`, `link_card`).
- `sass/main.scss` — Custom stylesheet (light/dark tokens, breakout grid).
- `static/` — Copied verbatim into `docs/` (`static/js/site.js`, opt-in `static/js/interactive.js`, auto-loaded self-hosted minimal Mermaid in `static/js/vendor/mermaid-minimal.min.js` + shared `static/js/mermaid-theme.js` + `static/js/mermaid-init.js`).
- `tools/wechat-export/` & `wechat.toml` — Standalone Rust CLI that consumes Zola-rendered HTML (plus `static/js/vendor/mermaid-minimal.min.js` + `mermaid-theme.js`) to export a WeChat Official Account ready preview & asset bundle into gitignored `.wechat-export/<slug>/` (guided by `.agents/skills/blog-to-wechat/SKILL.md`).
- `docs/` — Generated static output (**do not read or edit**).

## Writing Posts
- Use YAML frontmatter (`---`) with `title`, `date`, `taxonomies.tags`, and optional `draft` / `description` / `extra`:
  ```yaml
  ---
  title: Post Title
  date: 2026-11-29
  draft: true           # Optional: WIP post — skipped by `zola build`, previewable via `zola serve --drafts`
  taxonomies:
    tags: [ systems ]
  extra:
    kind: reading       # Optional: places post in homepage Readings section
    interactive: true   # Optional: loads /js/interactive.js
    styles: [ "w.css" ] # Optional: colocated CSS loaded only on this page
    scripts: [ "a.js" ] # Optional: colocated ES module loaded only on this page
  ---
  ```
- Place `<!-- more -->` after the intro summary; never put `<style>`, `<script>`, or large HTML blocks above it.
- Preserve the author's bilingual (EN/中文) voice and tone.

## Interactive & Animated Posts (Zola 0.23 Tera v2 Components)
- **Inline stage:** `{% <stage id="..." title="..." badge="..." wide={true} caption="..."> %}...{% </stage> %}` (no blank lines inside raw HTML blocks; prefix post CSS classes).
- **Isolated iframe animation:** `{{ <anim src="sim.html" title="..." height={430} wide={true} /> }}` (colocated HTML file; posts `{ type: "blog:anim-resize", height }` to `window.parent` and listens for `blog:visibility` / `blog:theme`).
- **Equation block:** `{% <equation> %}...{% </equation> %}`
- **Mat Frame image:** `{{ <frame src="photo.jpg" alt="..." caption="..." width={1600} height={900} wide={true} compact={false} tone="auto" /> }}` (colocated image inside a light/dark-adaptive gallery mat frame; `tone`: `"auto"` | `"dark"` | `"light"`; defaults to `loading="lazy"`; place on its own unindented line below `<!-- more -->`).
- **Editorial SVG diagram:** `{{ <diagram src="content/YYYY-MM-DD-slug/diagram.svg" caption="..." wide={true} /> }}` (inlines a colocated SVG at build time using `--diag-*` Light/Dark CSS tokens from `sass/main.scss`; automatically rasterized to `@2x` Light-mode PNG by `tools/wechat-export`; guided by `.agents/skills/blog-diagram/SKILL.md`).
- **Before / After compare slider:** `{{ <compare before="a.jpg" after="b.jpg" alt="..." caption="..." before_label="原片" after_label="调色后" width={852} height={477} /> }}` (interactive range-based image comparison slider inside a Mat Frame; supports mouse, touch, and keyboard).
- **Static video card:** `{{ <video_card url="https://..." title="..." thumb="cover.jpg" desc="..." duration="12:34" platform="Bilibili" /> }}` (zero-JS local-thumbnail video preview card; place on its own unindented line below `<!-- more -->`).
- **Static link card:** `{{ <link_card url="https://..." title="..." desc="..." source="微信公众号 · mp.weixin.qq.com" /> }}` (zero-JS external article bookmark card; optional local `thumb="..."`; place on its own unindented line below `<!-- more -->`).
- Pause `requestAnimationFrame` loops when paused, finished, off-screen (`window.BlogInteractive.observeVisibility`), or under `prefers-reduced-motion`.

## Skills & Workflows
- `.agents/skills/blog-write/SKILL.md` — Authoring/revising `index.zh.md` (or `index.md` for English-only posts) from voice dictation or notes.
- `.agents/skills/blog-translate/SKILL.md` — Translating `index.zh.md` → `index.md`, incremental sync, and stacked numbered author review workflow.
- `.agents/skills/blog-image/SKILL.md` — Image optimization, kebab-case naming, and `{{ <frame /> }}` embedding (updates all `index*.md` in bilingual bundles).
- `.agents/skills/blog-diagram/SKILL.md` — Editorial Light/Dark SVG diagrams (`--diag-*` tokens, review-copy-first, `{{ <diagram /> }}`).
- `.agents/skills/blog-to-wechat/SKILL.md` — Chinese-only (`index.zh.md`) WeChat Official Account export via `tools/wechat-export`.

## Build & Verify
- Install/upgrade pinned Zola: `./install_deps.sh`
- Verify without touching `docs/`: `zola check --skip-external-links --drafts`
- Preview locally (uses gitignored `public/`, never touches `docs/`): `zola serve` (or `zola serve --drafts` to include `draft: true` posts)
- Build before push (enforced by `.git/hooks/pre-push` via `./install_git_hooks.sh`): `zola build --output-dir docs --force`
