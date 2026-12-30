---
name: blog-diagram
description: >-
  Use this skill when designing, creating, or revising custom editorial SVG
  diagrams for blog posts in this repository. Enforces author copy review
  before drawing, matches the site's Editorial Revival + Lab Notebook palette
  with native Light/Dark theme CSS variables (zero neon AI-slop), and embeds
  colocated SVGs via the Zola {{ <diagram /> }} component.
---

# Blog Editorial SVG Diagrams (`{{ <diagram /> }}`)

Create clean, publication-grade SVG diagrams colocated inside `content/YYYY-MM-DD-slug/` that feel native to this blog's **Editorial Revival + Lab Notebook** design in both Light (`#faf9f6`) and Dark (`#0d131a`) modes, with zero JS and automatic WeChat `@2x` PNG export support.

## Core Principles

1. **Always Review Copy & Structure Before Drawing**:
   - **Never** generate or edit an SVG file first and surprise the author with unreviewed labels or jargon.
   - Always propose the plain-language layout (rows/boxes/arrows/labels in Chinese and English if bilingual) in chat first, confirm zero unwanted jargon for the target reader, and draw the SVG only after the author approves the structure.
2. **Zero AI-Slop Aesthetics**:
   - **Never** use dark navy `#0f172a` backgrounds with neon cyan/purple/pink radial glows or multi-color SaaS gradients.
   - Stay faithful to the blog's calm editorial paper & lab-notebook visual language: warm ivory surfaces in Light mode, quiet slate in Dark mode, 1px–1.8px hairline borders, crisp typography, and a restrained 2-accent hierarchy (signature forest green for primary highlights / I/O + warm ochre for key data/callout nodes).
3. **Native Light + Dark Theme Compatibility**:
   - Every color in the SVG **must** use the `--diag-*` CSS custom properties defined in `sass/main.scss` with explicit Light-mode fallback hex values (`var(--diag-card, #ffffff)`).
   - That way:
     - When inlined by `{{ <diagram /> }}`, clicking `#theme-toggle` switches the diagram seamlessly between Light and Dark mode with zero JS.
     - When opened standalone (Finder, GitHub, or WeChat headless Chrome export), the fallback hex values render a crisp Light-mode editorial diagram.
4. **Keep Markdown Clean & Bilingual-Safe**:
   - Store SVGs as colocated files (`<name>-zh.svg` and `<name>-en.svg` for bilingual posts, or `<name>.svg` if language-neutral).
   - Embed via a single unindented line below `<!-- more -->`:
     ```markdown
     {{ <diagram src="content/YYYY-MM-DD-slug/<name>-zh.svg" caption="..." wide={true} /> }}
     ```
   - Give every `<svg>` unique `id` prefixes (`diag-<slug>-...`) for `<marker>` / `<title>` / `<desc>` so multiple inlined SVGs on the same page never collide in DOM IDs!

## Color Token Reference (`sass/main.scss`)

Use these tokens (always with Light-mode fallback):

| Role | Token + Light Fallback | Usage |
| --- | --- | --- |
| Canvas | `var(--diag-bg, #faf9f6)` | Outer rounded frame fill |
| Swimlane / group | `var(--diag-lane, #f2f1ec)` | Subtle grouped section container |
| Outer / lane border | `var(--diag-border, #dfdcd3)` | Hairline borders (`1px`) |
| Standard card | `var(--diag-card, #ffffff)` / `var(--diag-card-border, #d5d2c9)` | Normal process steps |
| Primary text | `var(--diag-ink, #18232f)` | Titles, key labels |
| Secondary text | `var(--diag-muted, #4b6075)` | Subtitles, icons |
| Faint metadata | `var(--diag-faint, #64748b)` | Step numbers (`01`, `02`) |
| Primary accent (I/O) | `var(--diag-io-bg, #eef7f2)` / `var(--diag-io-border, #2f9e6e)` / `var(--diag-io-pill-bg, #1b744f)` / `var(--diag-io-pill-ink, #ffffff)` / `var(--diag-io-sub, #1c5c40)` | Highlighted Input / Output cards and key flow connectors |
| Secondary accent (Key Data) | `var(--diag-seq-bg, #fcf6ea)` / `var(--diag-seq-border, #c2872b)` / `var(--diag-seq-pill-bg, rgba(194, 135, 43, 0.14))` / `var(--diag-seq-ink, #8a560b)` | Highlighted core intermediate artifact |
| External input / reference | `var(--diag-db-bg, #f5f6f8)` / `var(--diag-db-border, #7c8fa6)` | Dashed external data sources (`stroke-dasharray="5 3.5"`) |
| Floating pill / arrow | `var(--diag-pill-bg, #ffffff)` / `var(--diag-pill-border, #cbd5e1)` / `var(--diag-arrow, #64748b)` | Connector labels and standard arrows |
| Icon tile | `var(--diag-icon-bg, #f2f1ec)` | Subtle rounded-square icon container |

## Layout & Typography Guardrails

- **Grid discipline**: Prefer 2–3 cards per row (stacked into 2 swimlanes for 5–6 step flows) over cramped 6-column horizontal strips. Standard `viewBox` width: `960`.
- **Generous padding & zero overlap**: Keep at least `16px` inner card padding, `>= 24px` vertical clearance between cross-lane connectors and neighboring boxes, and verify every text string's estimated pixel width fits comfortably inside its box without touching icons or borders.
- **Minimal vector icons**: Use clean 1.6px–1.8px stroke-only geometric icons (`36×36` tile) rather than emoji or cluttered clipart.
- **Accessibility**: Always include `role="img"`, `<title>`, and `<desc>` with unique IDs.
- **WeChat export**: `tools/wechat-export` automatically detects `<figure class="blog-diagram">` and rasterizes the `<svg>` to a `@2x` Light-mode PNG with caption — no extra work needed.

## Workflow

1. **Draft & Review Copy First**: Share the plain-language layout, node titles, subtitles, and external inputs in chat. Wait for author approval before writing any `.svg` file.
2. **Author the SVG(s)**: Create `<name>-zh.svg` (and `<name>-en.svg` for bilingual posts, wrapped in `<!-- review-en:start/end -->` in `index.md` per `blog-translate`).
3. **Embed with `{{ <diagram /> }}`**: Place on its own unindented line below `<!-- more -->`.
4. **Validate**:
   ```sh
   zola check --skip-external-links --drafts
   ```
   Remind the author to preview both Light and Dark themes locally via `zola serve --drafts`.
