---
name: blog-translate
description: >-
  Use this skill when translating a Chinese blog post (`index.zh.md`) in this
  repository into its English counterpart (`index.md`), syncing incremental
  Chinese edits into English, or processing the author's English translation
  review feedback. Owns ALL edits to `index.md` whenever `index.zh.md` exists
  in the same post bundle, and enforces the author's natural voice plus
  mandatory author review before publishing.
---

# Blog Translate (ZH → EN with Mandatory Author Review)

Translate blog posts in `content/YYYY-MM-DD-slug/` from the Chinese source of truth (`index.zh.md`) into English (`index.md`) while preserving the author's natural voice and enforcing 100% human review of every English sentence.

## Ownership & Boundaries

- **Whenever `index.zh.md` exists in a post bundle**:
  - `blog-write` owns `index.zh.md` only.
  - `blog-translate` owns **all** creation, syncing, and review revisions of `index.md`.
- **Never** set `draft: false` on `index.md` without the author's explicit approval.
- **Post-publish sync rule**: If `index.md` is **already published** (`draft: false`) and the author later edits `index.zh.md`, **never** flip `index.md` back to `draft: true` (that 404s a live URL!) and **never** write unreviewed English directly into a published `index.md`. Present the proposed English diff in chat first, and apply to `index.md` only after the author approves.

## Voice & Quality Guardrails (No AI Slop / No 翻译腔)

1. **Match the author's natural cadence**: Conversational, direct, first-person, mildly self-deprecating or playful where the Chinese is.
2. **Hard anti-AI-slop rules**:
   - Avoid LLM clichés (`delve`, `tapestry`, `embark`, `underscore`, `seamlessly`, `game-changer`, `it's worth noting`, `in conclusion`, `testament to`).
   - Avoid textbook participle-clause openers (`Hoping to...`, `Realizing that...`, `Having finished...`) when a plain two-sentence rhythm sounds more human.
   - Avoid adding em-dashes (`—`) or filler discourse markers (`honestly,`, `interestingly,`) that aren't in the Chinese original.
3. **Preserve the author's inline English verbatim**: When `index.zh.md` already contains English phrases (e.g., `going down the rabbit hole`, `pain point`, `in a nutshell`), keep the author's wording by default. If a technical or grammar tweak is helpful (e.g., `Gene sequence` → `DNA sequencing`), propose it explicitly in the **Quick Choices** section rather than changing it silently.
4. **Lock terminology across turns**: Before translating a new section of an existing `index.md`, scan already-approved sections of `index.md` to keep recurring domain terms consistent (e.g., `genetic test` vs `DNA test`, `raw data`, `reads`, `FASTQ`).

## Scoped Review Markers (Enforced by `pre-push` Hook)

- **Body blocks**: Wrap every newly translated or modified block in **paired, scoped markers** so partial approvals never accidentally unmark trailing paragraphs:
  ```html
  <!-- review-en:start id=sec-intro -->
  ...translated paragraphs...
  <!-- review-en:end id=sec-intro -->
  ```
  - **Never** place `<!-- review-en:... -->` above `<!-- more -->` (Zola includes content above `<!-- more -->` in `<meta name="description">` and `atom.xml` summaries!). For the intro above `<!-- more -->`, track it in frontmatter `extra.review_en_pending` instead!
- **Frontmatter (`title`, `description`, `intro`)**: Track pending review items cleanly in `index.md` frontmatter under `extra`:
  ```yaml
  extra:
    review_en_pending: [ title, intro ]
  ```
  Remove each item as the author approves it, and delete `review_en_pending` completely once empty.
- `.git/hooks/pre-push` blocks pushing any non-draft (`draft != true`) post that still contains `review-en:` comments or `review_en_pending` in frontmatter.

## Workflow

### Step 1: Identify Scope (Two-Tier Sync Detection)
1. Read `content/<slug>/index.zh.md` and `content/<slug>/index.md` (if it exists).
2. **If `index.md` does not exist yet**:
   - Check `index.zh.md` frontmatter for `aliases`: **never** copy a root-path `/<slug>/` alias into `index.md` — and flag that the `/<slug>/` alias in `index.zh.md` **must be removed before `index.md` is published** (otherwise Zola has a URL path collision).
   - Create `index.md` with `draft: true`, matching `date`, `taxonomies.tags`, and `extra` (`styles`/`scripts`/`interactive` if any) plus `review_en_pending: [ title, intro ]`.
3. **If `index.md` already exists (incremental sync)**:
   - **Tier 1 (Baseline-aware git diff)**: If `index.md` records `extra.zh_synced_commit`, inspect `git diff <sha>..HEAD -- content/<slug>/index.zh.md` and `git diff HEAD -- content/<slug>/index.zh.md`.
   - **Tier 2 (Mandatory structural + semantic fallback)**: Whenever `index.zh.md` is untracked, uncommitted across multiple turns, or lacks `zh_synced_commit`, read both files in full, align by headings (`##`/`###`), Zola components, and paragraph order, and update **only** missing or semantically changed passages. Explicitly note skipped (already-aligned) sections in your reply.
   - When syncing from a clean committed `index.zh.md`, update `extra.zh_synced_commit: "<short-sha>"` in `index.md` once the synced edits are approved.

### Step 2: Translate Section-by-Section (Special Surfaces Checklist)
- **Batch cap**: Translate and submit **at most 1 section or ~6–8 paragraphs per turn**. For longer sections, split into Part 1/2, Part 2/2 and pause for review before continuing.
- **Structure**: Keep heading levels (`##`, `###`), `<!-- more -->`, and colocated asset filenames aligned between `index.zh.md` and `index.md`.
- **Zola components**: Translate human-facing attributes:
  - `stage` / `anim`: `title`, `badge`, `caption`
  - `frame`: `alt`, `caption`
  - `diagram`: `caption` + localized `<name>-en.svg` counterpart (following `blog-diagram`)
  - `compare`: `alt`, `caption`, `before_label`, `after_label`
  - `video_card`: `title`, `desc`, `cta`, `platform`
  - `link_card`: `title`, `desc`, `source`
  - `equation`: keep math identical; translate prose notes if any
- **Code & Mermaid**: Translate Mermaid `title` and human-readable node labels (keep identifiers/formulas intact); translate Chinese inline comments inside code/JSON blocks while keeping commands, keys, filenames, and raw values verbatim.
- **Chinese-only links / videos (Bilibili, WeChat)**: Keep working URLs, translate `title`/`desc`/`cta`, and add `(in Chinese)` where helpful for English readers.
- **Colocated interactive HTML/JS**: Do not duplicate `.html`/`.js` files unless asked; keep shared widgets linked as-is and flag if hardcoded Chinese UI strings exist inside them.

### Step 3: Present Stacked Numbered Review Packet
**Do NOT use Markdown tables** (they break on multi-line paragraphs, `|`, code blocks, and narrow screens). Present **Stacked Numbered Pairs** instead:

```markdown
**#0 [Title]**
> **ZH**: ...
- **EN**: ...

**#1**
> **ZH**: ...
- **EN**: ...

**#2 [frame: `photo.jpg`]**
- `caption` ZH → EN: ...
- `alt` ZH → EN: ...

**Quick Choices (optional)**
- **#1**: A) `...`  vs  B) `...`
```

Always end with:
- Remaining pending review scopes (from `review_en_pending` / `review-en:start`).
- Reminder that `index.md` stays `draft: true` until approved (or, for already-published posts, that edits are staged in chat only until approved).

### Step 4: Apply Review Feedback & Verify
When the author replies (e.g., `"1B, 3改成..., 其余过"`):
1. Apply the requested edits to `index.md`.
2. Remove `<!-- review-en:start/end -->` (or shrink the range on partial approval) and remove approved items from `extra.review_en_pending`.
3. Run validation including drafts:
   ```sh
   zola check --skip-external-links --drafts
   ```
   Also verify every component `src` path exists on disk and translated internal `#anchor` links match the English heading slugs.
4. Before setting `draft: false` (only on explicit author approval):
   - Run `grep -En "review-en:|review_en_pending|\[TODO" content/<slug>/index.md` to confirm zero pending markers remain.
   - Check `content/<slug>/index.zh.md` and remove any root-path `/<slug>/` alias if present so Zola has no URL collision.
