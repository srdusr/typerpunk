#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")"

cargo build --manifest-path ../crates/wasm/Cargo.toml --target wasm32-unknown-unknown --release --locked
target_dir="$(cargo metadata --manifest-path ../Cargo.toml --format-version=1 --no-deps --locked | \
    deno eval --no-config --no-npm --no-remote 'console.log(JSON.parse(await new Response(Deno.stdin.readable).text()).target_directory)')"

mkdir -p wasm dist/src/data dist/wasm
wasm-bindgen "$target_dir/wasm32-unknown-unknown/release/typerpunk_wasm.wasm" --target web --out-dir wasm
(
    cd src
    sources=(./*.ts ./screens/*.ts)
    deno check --config ../deno.json --no-npm --no-remote --unstable-sloppy-imports "${sources[@]}"
    deno transpile --config ../deno.json --no-npm --no-remote \
        --outdir ../dist/src "${sources[@]}"
)

cp index.html dist/
cp src/styles.css dist/src/
cp src/data/store.json dist/src/data/
cp wasm/typerpunk_wasm.js wasm/typerpunk_wasm_bg.wasm dist/wasm/
