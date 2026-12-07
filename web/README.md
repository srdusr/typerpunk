# Web client

The client uses browser APIs and TypeScript. Rust supplies the typing engine
and passage packs through WebAssembly.

## Requirements

- Rust with the `wasm32-unknown-unknown` target.
- Deno 2.9.8 for type checking, compilation, and the local static server.
- The `wasm-bindgen` CLI matching the version of `wasm-bindgen` in `Cargo.lock`.

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked wasm-bindgen-cli --version 0.2.127
```

## Run it

From the repository root:

```sh
./web/launch.sh
```

Open http://localhost:4173. Re-run the build after changing TypeScript, Rust,
or the passage packs. The build reads local TypeScript modules and produces
static files in `web/dist/`; it uses no npm packages or CDN scripts.

The [local API](../docs/development.md#run-the-api-locally) adds accounts,
leaderboards, friends, and multiplayer. See the [browser test guide](tests/README.md)
for Playwright.
