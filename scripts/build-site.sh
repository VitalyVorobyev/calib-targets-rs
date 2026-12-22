#!/usr/bin/env bash
# Build the unified GitHub Pages tree locally:
#   public/                -> landing page (.github/pages/) + performance report
#   public/book/           -> mdBook (book chapters)
#   public/api/            -> cargo doc workspace API reference
#   public/demo/           -> redirect to the lab (.github/pages/demo/)
#
# Mirrors the layout produced by .github/workflows/docs.yml.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(dirname "$SCRIPT_DIR")"
cd "$ROOT_DIR"

echo "==> Building cargo doc..."
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps
printf '<meta http-equiv="refresh" content="0; url=calib_targets_core/index.html">\n' \
  > target/doc/index.html

echo "==> Building mdBook..."
mdbook build book

echo "==> Assembling public/..."
rm -rf public
mkdir -p public/api public/book
rsync -a .github/pages/ public/
rsync -a target/doc/    public/api/
rsync -a book/book/     public/book/

echo "==> Done. Serve the site with: python3 -m http.server -d public 8080"
