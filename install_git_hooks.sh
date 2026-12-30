#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(git rev-parse --show-toplevel)"
HOOK_PATH="${REPO_ROOT}/.git/hooks/pre-push"

# 1. Create the pre-push hook file
cat << 'EOF' > "$HOOK_PATH"
#!/bin/bash

REPO_ROOT="$(git rev-parse --show-toplevel)"
VERSION_FILE="${REPO_ROOT}/.zola-version"

if [ -f "$VERSION_FILE" ]; then
  EXPECTED_VERSION="$(tr -d '[:space:]' < "$VERSION_FILE" | sed 's/^v//')"

  if ! command -v zola >/dev/null 2>&1; then
    echo "❌ zola is not installed (expected ${EXPECTED_VERSION})."
    echo "   Run ./install_deps.sh to install it."
    exit 1
  fi

  ACTUAL_VERSION="$(zola --version | awk '{print $2}')"
  if [ "$ACTUAL_VERSION" != "$EXPECTED_VERSION" ]; then
    echo "❌ Zola version mismatch: found ${ACTUAL_VERSION}, expected ${EXPECTED_VERSION} (from .zola-version)."
    echo "   Run ./install_deps.sh to install the pinned version."
    exit 1
  fi
fi

# Block pushing published (non-draft) posts that still contain unreviewed translation markers
REVIEW_FAIL=0
for md in "${REPO_ROOT}"/content/*/index*.md; do
  [ -f "$md" ] || continue
  # Extract YAML/TOML frontmatter (between first two --- or +++ lines)
  FM="$(awk 'NR==1 && ($0=="---" || $0=="+++") {delim=$0; next} delim && $0==delim {exit} delim {print}' "$md")"
  if echo "$FM" | grep -Eq '^[[:space:]]*draft[[:space:]]*[:=][[:space:]]*true([[:space:]]|$)'; then
    continue
  fi
  if grep -Eq '<!-- *(TODO: *review-en|review-en:)' "$md" || echo "$FM" | grep -Eq '^[[:space:]]*review_en_pending[[:space:]]*:'; then
    echo "❌ Unreviewed English translation marker found in published post: ${md#${REPO_ROOT}/}"
    echo "   Review and remove review-en markers (or keep draft: true) before pushing."
    REVIEW_FAIL=1
  fi
done
if [ "$REVIEW_FAIL" -ne 0 ]; then
  exit 1
fi

echo "🚀 Running Zola build before push..."

# Run the Zola build command
# We use --force to ensure the docs directory is overwritten correctly
zola build --output-dir docs --force

# Check if the build succeeded
if [ $? -ne 0 ]; then
  echo "❌ Zola build failed. Push aborted."
  exit 1
fi

# Check if there are unstaged changes in the docs/ folder
if [ -n "$(git status --porcelain docs/)" ]; then
  echo "⚠️  The 'docs/' folder is out of sync with your changes."
  echo "Please stage and commit the updated build before pushing."
  exit 1
fi

echo "✅ Build looks good. Proceeding with push."
exit 0
EOF

# 2. Make the script executable
chmod +x "$HOOK_PATH"
echo "✅ Installed pre-push hook at ${HOOK_PATH}"
