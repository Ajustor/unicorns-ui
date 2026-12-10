#!/usr/bin/env sh
# The gallery as a web page, in web/dist: index.html, the icon, and the
# gallery compiled to WebAssembly (pkg/).
#
# Needs the wasm32-unknown-unknown target and wasm-bindgen-cli at the
# version of the wasm-bindgen crate in Cargo.lock:
#   rustup target add wasm32-unknown-unknown
#   cargo install wasm-bindgen-cli --version <that version> --locked
# wasm-opt (binaryen), if found, makes the module smaller.
#
# To see it: serve web/dist (python3 -m http.server -d web/dist) and open
# http://localhost:8000.
set -eu
cd "$(dirname "$0")/.."

cargo build --release --example gallery --target wasm32-unknown-unknown
rm -rf web/dist
mkdir -p web/dist
wasm-bindgen --target web --no-typescript --out-dir web/dist/pkg --out-name gallery \
  target/wasm32-unknown-unknown/release/examples/gallery.wasm
if command -v wasm-opt >/dev/null 2>&1; then
  wasm-opt -Oz --enable-bulk-memory --enable-nontrapping-float-to-int \
    -o web/dist/pkg/gallery_bg.wasm web/dist/pkg/gallery_bg.wasm
fi
cp web/index.html assets/icon.png web/dist/
echo "web/dist is ready"
