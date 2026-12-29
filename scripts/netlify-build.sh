#!/usr/bin/env bash
# Netlify build script for the Portfolio 2.0 Rust/WebAssembly frontend.
#
# 1. Verify (or install) Rust stable + the wasm32-unknown-unknown target.
# 2. Verify (or install) a pinned Trunk release.
# 3. trunk build --release  ->  dist/
# 4. Verify dist/index.html exists; fail hard otherwise.
set -euo pipefail

TRUNK_VERSION="0.22.3"
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"

log() { printf '\n==> %s\n' "$*"; }
die() { printf 'ERROR: %s\n' "$*" >&2; exit 1; }

# Make cargo/rustup available when installed by this script.
if [ -f "$HOME/.cargo/env" ]; then
  # shellcheck disable=SC1091
  . "$HOME/.cargo/env"
fi

# --- 1. Rust toolchain -----------------------------------------------------
log "Checking Rust toolchain"
if ! command -v rustup >/dev/null 2>&1; then
  if ! command -v cargo >/dev/null 2>&1; then
    log "rustup not found - installing Rust (stable, minimal profile)"
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
      | sh -s -- -y --profile minimal --no-modify-path
    # shellcheck disable=SC1091
    . "$HOME/.cargo/env"
  fi
fi

command -v rustup >/dev/null 2>&1 || die "rustup is unavailable and could not be installed"
command -v cargo  >/dev/null 2>&1 || die "cargo is unavailable"

log "rustc: $(rustc --version)"
log "cargo: $(cargo --version)"

log "Adding wasm32-unknown-unknown target"
rustup target add wasm32-unknown-unknown

# --- 2. Trunk (pinned) -----------------------------------------------------
if ! command -v trunk >/dev/null 2>&1; then
  log "Trunk not found - installing Trunk v${TRUNK_VERSION}"
  ARCH="$(uname -m)"
  case "$ARCH" in
    x86_64)  TRUNK_TARGET="x86_64-unknown-linux-gnu" ;;
    aarch64) TRUNK_TARGET="aarch64-unknown-linux-gnu" ;;
    *)       TRUNK_TARGET="" ;;
  esac

  INSTALLED=0
  if [ -n "$TRUNK_TARGET" ]; then
    if curl -fsSL --retry 3 \
        "https://github.com/thedodd/trunk/releases/download/v${TRUNK_VERSION}/trunk-${TRUNK_TARGET}.tar.gz" \
        -o /tmp/trunk.tar.gz; then
      mkdir -p "$HOME/.cargo/bin"
      if tar -xzf /tmp/trunk.tar.gz -C "$HOME/.cargo/bin" trunk 2>/dev/null; then
        chmod +x "$HOME/.cargo/bin/trunk"
        # shellcheck disable=SC1091
        . "$HOME/.cargo/env" 2>/dev/null || true
        INSTALLED=1
      fi
    fi
  fi

  if [ "$INSTALLED" -ne 1 ] || ! command -v trunk >/dev/null 2>&1; then
    log "Falling back to cargo install trunk --version ${TRUNK_VERSION}"
    cargo install trunk --version "$TRUNK_VERSION" --locked
  fi
fi

command -v trunk >/dev/null 2>&1 || die "trunk is unavailable"
log "trunk: $(trunk --version)"

# --- 3. Build --------------------------------------------------------------
log "Running trunk build --release"
trunk build --release

# --- 4. Verify -------------------------------------------------------------
log "Verifying build output"
[ -f dist/index.html ] || die "dist/index.html was not produced by the build"
[ -d dist ] || die "dist/ directory is missing"

log "Build OK - dist/ contents:"
ls -la dist

exit 0
