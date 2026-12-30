---
name: blog-image
description: >-
  Use this skill when adding, optimizing, renaming, or styling images and
  screenshots in a blog post in this repository. Tunes file size and format for
  fast web loading without losing sharpness, replaces pure-text UI captures with
  code/tree blocks when cleaner, and embeds images in the Zola {{ <frame /> }}
  Mat Frame component for consistent Light and Dark mode presentation.
---

# Blog Image Optimization & Mat Frame Skill

Prepare and embed images in `content/YYYY-MM-DD-slug/` page bundles so posts load fast on the web, stay crisp on Retina screens, prevent layout shift (CLS), and look cohesive across both Light (`#faf9f6`) and Dark (`#0d131a`) themes without external dependencies.

## Hard Rules (from `AGENT.md`)

- **Zero Node / zero npm / zero external CDNs**: Use macOS built-in `sips` (or other already-installed local tools) and Zola's built-in `{{ <frame /> }}` component.
- **Never edit `docs/`** or read/write files outside this repository.
- **Never place `{{ <frame /> }}` above `<!-- more -->`**: Homepage excerpts and `<meta name="description">` run `page.summary | striptags`, which strips `<img>` and leaks `<figcaption>` text into summaries.
- **Never distort photography / color-grading accuracy**: Never apply CSS brightness/contrast dimming filters to photographs or color-comparison shots (use `tone="light"` only on bright-white UI screenshots).

## Workflow

### Step 1: Audit Images Before Optimizing
Inspect all image files in the target post bundle (`ls -lh` + `sips -g pixelWidth -g pixelHeight -g format -g hasAlpha -g profile`) and visually read screenshots to decide:

1. **Should this even be an image?**
   - Pure-text UI captures (e.g., macOS Finder file lists, terminal logs, JSON/YAML dumps, simple tables) are sharper, lighter, searchable, and automatically theme-aware when converted into a fenced `text` / `tree` code block instead of a screenshot.
   - If converting a screenshot to text, delete the obsolete screenshot file so no orphan asset remains — and check **all** `index*.md` files (`index.zh.md` and `index.md`) in the bundle so no sibling language file is left with a broken image link.
2. **Are there unreferenced or duplicate screenshots?**
   - Flag orphan files in the bundle so the author can either embed or remove them.

### Step 2: Descriptive Kebab-Case Filenames
Rename generic captures (e.g., `Screenshot 2026-12-07 at 20.56.40.png`, `03_foo.jpg`) to concise, lowercase, descriptive `kebab-case` names with no spaces (so Markdown and HTML never need `<...>` escaping). In bilingual bundles (`index.zh.md` + `index.md`), update references in **both** Markdown files whenever a shared asset is renamed:

- Good: `wb-rescue-before-after.jpg`, `gpx-elevation-title-cards.png`, `zoompan-jitter-bug-chat.png`
- Bad: `Screenshot 2026-12-07 at 20.56.40.png`, `image1.png`

### Step 3: Tune Resolution, Color Profile & Format for Web Load Speed
Match target dimensions to the blog's layout grid (`--prose-width: 68ch` ~ 700px CSS; `--wide-width: 1000px` CSS) at 2x Retina density:

| Image Category | Format | Target Max Edge | Quality (`sips`) | Why |
| --- | --- | --- | --- | --- |
| **Pure photos & photo comparisons** (e.g., landscapes, exposure lifts) | `.jpg` | `1600px` (prose) / `1800px` (wide) | `formatOptions 78` | Drops 1–2 MB Retina PNGs to ~100–250 KB with visually lossless clarity |
| **Photo + UI hybrid screenshots** (e.g., side-by-side chat + photo grid) | `.jpg` | `1800px` (wide) | `formatOptions 78`–`82` | Huge size savings; always visually inspect small CJK UI text after conversion |
| **Pure UI text, 1px line art, flat vector/title cards** | `.png` | Keep native (or <= `1600px`) | Lossless PNG | Prevents JPEG chroma artifacts and ringing around thin lines and small text |
| **Already-compressed color-grading JPEGs** | Keep `.jpg` | Leave untouched if <= ~400 KB | — | Avoid double-JPEG degradation on subtle color comparisons |

#### macOS `sips` Guardrails
- **Convert device-specific ICC profiles to sRGB**: macOS screenshots often embed a hardware `Color LCD` profile that shifts colors in unmanaged browsers. Match to sRGB when converting:
  ```sh
  sips -Z 1800 -m '/System/Library/ColorSync/Profiles/sRGB Profile.icc' \
    -s format jpeg -s formatOptions 78 input.png --out output.jpg
  ```
- **Never upscale**: Only pass `-Z <max>` when `max(pixelWidth, pixelHeight) > target`; `sips -Z` will enlarge smaller images! Omit `-Z` when the image is already within bounds.
- **Check transparency (`hasAlpha`) before PNG → JPEG**: If a PNG has transparent rounded corners or drop shadows (`hasAlpha: yes`), JPEG flattening can leave black corner fringes. Visually inspect converted outputs via `read_file` before deleting the original PNG.
- Record final `pixelWidth` and `pixelHeight` (`sips -g pixelWidth -g pixelHeight`) so Step 4 can pass `width` and `height` to prevent CLS.

### Step 4: Embed with the `{{ <frame /> }}` Mat Frame Component

Use the reusable Tera v2 component defined in `templates/components.html` and styled in `sass/main.scss`:

```markdown
{{ <frame src="wb-rescue-before-after.jpg" alt="左侧为调色诊断文本，右侧为原片与线性白平衡抢救后的四宫格对比" caption="Day 0 蓝峰 `VID_002` 白平衡抢救：从阿凡达蓝拉回自然色温" width={1800} height={712} wide={true} tone="dark" /> }}
```

#### Markdown Placement Rules
- Always place `{{ <frame ... /> }}` on its **own unindented line** with blank lines above and below.
- Never nest `wide={true}` inside a list item or blockquote (the `.article-body > .blog-frame.is-wide` grid breakout requires `<figure>` to be a direct child of `.article-body`).

#### Component Parameters
- `src` *(required)*: Relative filename inside the post bundle.
- `alt` *(recommended)*: Visual description for screen readers and broken-image fallback. Keep it distinct from `caption` (or leave `alt=""` when `caption` already fully describes the image) so assistive tech does not announce identical text twice.
- `caption` *(optional)*: Centered editorial `<figcaption>` rendered beneath the mat frame (supports inline Markdown such as `` `code` `` and `*emphasis*`; prefer typographic quotes `“...”` over raw `"`).
- `width` / `height` *(recommended)*: Intrinsic pixel dimensions (`pixelWidth` / `pixelHeight`) to reserve layout space and prevent CLS while lazy-loading.
- `id` *(optional)*: Anchor ID for deep-linking to a figure.
- `wide` *(default `false`)*: Set `wide={true}` to break out to the 1000px grid (`--wide-width`) for multi-panel comparisons, dual-pane screenshots, panoramas, or contact sheets.
- `compact` *(default `false`)*: Set `compact={true}` (`max-width: 520px`, centered) for tall/portrait UI screenshots so they don't monopolize a desktop viewport. (If both `wide` and `compact` are passed, `compact` wins.)
- `tone` *(default `"auto"`)*:
  - `"auto"`: Balanced gallery mat with zero color/brightness alteration. Use for photography, contact sheets, and color-grading comparisons.
  - `"dark"`: For dark-mode app screenshots and black-background cards — cushions the black slab in a deeper warm mat on Light mode (`#eae6dd`) and adds a crisp high-contrast rim (`rgba(255,255,255,0.20)`) on an elevated slate mat (`#16202c`) in Dark mode so edges never dissolve into `#0d131a`.
  - `"light"`: For bright white-background UI screenshots — gently softens glaring white (`brightness(0.86) contrast(1.04)`) with a dark hairline in Dark mode while leaving Light mode untouched.
- `loading` *(default `"lazy"`)*: Defaults to `loading="lazy" decoding="async"`. Set `loading="eager"` (also emits `fetchpriority="high"`) only for an above-the-fold lead image.
- `class` *(optional)*: Extra CSS class for post-specific styling.

#### Quick Sizing & Tone Guide
- **4-panel comparison / color grading / panorama / contact sheet** → `wide={true}` + `tone="auto"` (or `tone="dark"` if framed in dark app chrome)
- **Dark-mode chat or editor screenshot (landscape / dual-pane)** → `wide={true}` + `tone="dark"`
- **Dark-mode chat screenshot (portrait / tall)** → `compact={true}` + `tone="dark"`
- **Light-mode app screenshot (when text replacement isn't suitable)** → `tone="light"` (+ `compact={true}` if tall)

### Step 5: Validate
1. Run Zola's built-in check (never touches `docs/`):
   ```sh
   zola check --skip-external-links --drafts
   ```
2. **Verify every `frame` `src` exists on disk** (`zola check` validates Markdown `![](...)` links, NOT raw HTML `<img src="...">` emitted by Tera components!):
   - Confirm each `src="..."` across **all** `index*.md` files (`index.zh.md` and `index.md`) in the post bundle resolves to an actual file on disk, and no obsolete pre-conversion PNGs remain.
   - If you embedded a new image into `index.zh.md` on a bilingual post, remind the author to sync the `{{ <frame /> }}` (with translated `alt`/`caption`) into `index.md` via `blog-translate`.
3. Remind the author to preview both Light and Dark modes locally via `zola serve --drafts`.
