---
name: blog-write
description: >-
  Use this skill when the user writes, dictates (语音输入), expands, or revises
  a blog post in this repository. Cleans voice-dictation errors and obvious
  logic issues while strictly honoring the author's original voice and phrasing,
  and inserts the text into the right position in the post.
---

# Blog Write (Voice-Dictation Friendly)

Help the author write and iterate on blog posts in `content/YYYY-MM-DD-slug/index.zh.md` (Chinese primary draft) — or `index.md` **only** for English-only posts that have no `index.zh.md` — primarily from raw **voice dictation (语音输入)** or rough notes.

> **Bilingual Boundary**: If a post bundle has both `index.zh.md` and `index.md`, `blog-write` edits **`index.zh.md` only**. Never edit `index.md` here — all English translation, syncing, and review edits belong to the `blog-translate` skill.

## Core Principle: Honor the Author's Voice

The author's words come first. Act as a careful copy-editor and structural assistant, **not** a ghostwriter.

- **Preserve the original text**: Keep the author's wording, sentence cadence, colloquialisms, self-deprecating humor, personal perspective, and natural bilingual (EN/中文) code-switching (e.g., `pain point`, `workflow`, `workaround`, `In hindsight`).
- **Never rewrite into "AI prose"**: Do not turn conversational writing into polished essays (no AI 腔, 散文味, 翻译腔, or 营销号感). Do not add dramatic hooks, generic wrap-up summaries, or filler transitions unless minimally needed to stitch a seam.
- **Never invent facts or numbers**: If the author dictates a placeholder (e.g., `xxGB`, "这里以后放截图", "回头补个链接") or leaves a detail fuzzy, preserve it as a `[TODO: ...]` note instead of guessing.

## What to Fix (Minimal, Surgical Edits Only)

### 1. Voice Dictation / ASR Errors (语音输入常见错误)
Fix clear speech-to-text glitches with the smallest possible change.

### 2. Obvious Logic & Consistency Issues
Check the dictated text both internally and against the rest of the post:
- **Fix directly** when unambiguous: obvious timeline slips, reversed cause/effect, mismatched pronoun/subject, or terminology inconsistent with earlier paragraphs in the same post.
- **Flag instead of guessing** when substantive: factual contradictions, missing reasoning steps, unsupported claims, or unclear references. Keep the author's draft text (or mark `[TODO: ...]`) and call the issue out in your reply.

## Workflow

### Step 1: Locate the Target Post
1. If the user specifies a post or file, read it in full (`content/<slug>/index.zh.md` or `content/<slug>/index.md`).
2. Otherwise, identify the active draft:
   - Check `git status` for recently modified `content/*/index*.md` files.
   - Check for `draft: true` posts under `content/`.
   - If multiple active drafts exist and the target is ambiguous, ask the user which post to update.
3. If the user is starting a **new post** from dictation:
   - Create `content/YYYY-MM-DD-<slug>/index.zh.md` (for Chinese posts; or `index.md` for English-only) using YAML frontmatter per `AGENT.md` (`title`, `date`, `draft: true`, `taxonomies.tags`).
   - Place `<!-- more -->` after the intro summary once an intro exists (never place `<style>`, `<script>`, or large HTML blocks above it).

### Step 2: Map Structure & Choose the Right Position
Before editing, inspect the full outline of the post: headings, narrative arc, existing author paragraphs, `[TODO]` placeholders, and any AI-generated skeleton sections.

Place the cleaned text where it logically belongs rather than blindly appending to the end:
- **Replace or absorb placeholders / AI skeletons**: If the dictated passage covers the same topic as a `[TODO]` marker or an earlier AI-generated skeleton paragraph, replace or merge with that block so the post does not repeat the same point twice.
- **Extend an existing section**: Insert immediately next to the most closely related paragraph or anecdote. Keep surrounding author-written paragraphs untouched unless a tiny connective tweak is needed at the boundary.
- **Split multi-topic dictation**: Voice dictation often rambles across multiple topics in one turn. If the input clearly belongs in two or more sections, split and route each part to its matching section.
- **Create a new subsection/section**: Only add a new heading (matching the post's existing heading level, e.g. `##` / `###`) when the content introduces a genuinely new topic not covered by existing headings.
- **When placement is genuinely ambiguous**: Choose the strongest default (or ask first if it significantly reshapes the post) and explicitly note the placement in your reply so the user can redirect it in one sentence.

### Step 3: Apply Edits & Respect Site Rules
- Keep Markdown light and clean: code spans for commands/filenames/technical tokens where helpful, relative paths for colocated images, and clean `[TODO: ...]` markers for items the author wants to fill later.
- Follow `AGENT.md` hard rules:
  - Never read or write files outside this repository.
  - Never read or manually edit `docs/` (generated solely by `zola build`).
  - Keep everything zero-Node / zero-npm and free of external CDNs.

### Step 4: Validate When Needed
- If you created a new post or edited frontmatter, internal links, images, or Zola shortcodes/components, run:
  ```sh
  zola check --skip-external-links --drafts
  ```

### Step 5: Reply with a Concise Edit Receipt
After editing, always give the user a short, scannable report so they can verify their intent was honored:
1. **Placement**: Which section(s) each chunk was inserted into (and whether any `[TODO]` or AI skeleton was replaced/merged).
2. **Fixes made**: Brief `before → after` bullet list of dictation typos, grammar untanglings, and minor logic fixes.
3. **Logic / Content flags** *(only if any)*: Ambiguities, contradictions, or missing details (`[TODO]`) that need the author's decision.
4. **English sync note** *(if `index.md` exists in the same bundle)*: Add a 1-line note that `index.md` now needs sync via `blog-translate` (or chain into `blog-translate` if the author asked to sync English in the same turn).
