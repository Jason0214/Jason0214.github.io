#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
VERSION_FILE="${SCRIPT_DIR}/.zola-version"
FORCE=false

usage() {
  cat <<'EOF'
Usage: ./install_deps.sh [--force]

Installs the Zola version pinned in .zola-version from official GitHub Releases.

Options:
  --force   Reinstall even if the pinned version is already active
  -h, --help  Show this help message

Environment variables:
  ZOLA_INSTALL_DIR  Override installation directory (default: replaces an
                    existing writable zola binary in place, or ~/.local/bin)
EOF
}

while [ $# -gt 0 ]; do
  case "$1" in
    --force)
      FORCE=true
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "Error: unknown argument '$1'" >&2
      usage >&2
      exit 1
      ;;
  esac
done

if [ ! -f "$VERSION_FILE" ]; then
  echo "Error: ${VERSION_FILE} not found." >&2
  exit 1
fi

PINNED_VERSION="$(tr -d '[:space:]' < "$VERSION_FILE" | sed 's/^v//')"
if [ -z "$PINNED_VERSION" ]; then
  echo "Error: ${VERSION_FILE} is empty." >&2
  exit 1
fi

EXISTING_BIN=""
if command -v zola >/dev/null 2>&1; then
  EXISTING_BIN="$(command -v zola)"
  CURRENT_VERSION="$(zola --version | awk '{print $2}')"
  if [ "$CURRENT_VERSION" = "$PINNED_VERSION" ] && [ "$FORCE" = false ]; then
    echo "✅ zola ${PINNED_VERSION} is already installed at ${EXISTING_BIN}."
    exit 0
  fi
fi

OS="$(uname -s)"
ARCH="$(uname -m)"

case "${OS}:${ARCH}" in
  Darwin:arm64|Darwin:aarch64)
    TARGET="aarch64-apple-darwin"
    ;;
  Darwin:x86_64)
    TARGET="x86_64-apple-darwin"
    ;;
  Linux:x86_64)
    TARGET="x86_64-unknown-linux-gnu"
    ;;
  Linux:aarch64|Linux:arm64)
    TARGET="aarch64-unknown-linux-gnu"
    ;;
  *)
    echo "Error: unsupported platform ${OS}/${ARCH}." >&2
    echo "Install from source instead:" >&2
    echo "  cargo install --locked --force --git https://github.com/getzola/zola --tag v${PINNED_VERSION}" >&2
    exit 1
    ;;
esac

if ! command -v curl >/dev/null 2>&1; then
  echo "Error: curl is required to download Zola." >&2
  exit 1
fi
if ! command -v tar >/dev/null 2>&1; then
  echo "Error: tar is required to extract Zola." >&2
  exit 1
fi

if [ -n "${ZOLA_INSTALL_DIR:-}" ]; then
  INSTALL_DIR="$ZOLA_INSTALL_DIR"
elif [ -n "$EXISTING_BIN" ] && [ ! -L "$EXISTING_BIN" ] && [ -w "$(dirname "$EXISTING_BIN")" ]; then
  INSTALL_DIR="$(dirname "$EXISTING_BIN")"
else
  INSTALL_DIR="${HOME}/.local/bin"
fi

ARCHIVE="zola-v${PINNED_VERSION}-${TARGET}.tar.gz"
URL="https://github.com/getzola/zola/releases/download/v${PINNED_VERSION}/${ARCHIVE}"

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

echo "⬇️  Downloading Zola v${PINNED_VERSION} (${TARGET})..."
curl -fsSL "$URL" -o "${TMP_DIR}/${ARCHIVE}"

tar -xzf "${TMP_DIR}/${ARCHIVE}" -C "$TMP_DIR" zola

mkdir -p "$INSTALL_DIR"
chmod +x "${TMP_DIR}/zola"
mv -f "${TMP_DIR}/zola" "${INSTALL_DIR}/zola"

if [ "$OS" = "Darwin" ] && command -v xattr >/dev/null 2>&1; then
  xattr -d com.apple.quarantine "${INSTALL_DIR}/zola" 2>/dev/null || true
fi

INSTALLED_VERSION="$("${INSTALL_DIR}/zola" --version | awk '{print $2}')"
echo "✅ Installed zola ${INSTALLED_VERSION} to ${INSTALL_DIR}/zola"

ACTIVE_BIN="$(command -v zola || true)"
if [ "$ACTIVE_BIN" != "${INSTALL_DIR}/zola" ]; then
  echo ""
  echo "⚠️  Note: 'zola' in your PATH currently resolves to: ${ACTIVE_BIN:-<not found>}"
  echo "   Ensure ${INSTALL_DIR} appears first in your PATH, e.g.:"
  echo "     export PATH=\"${INSTALL_DIR}:\$PATH\""
fi
