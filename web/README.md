# TyperPunk web client

The browser client is written in HTML, CSS, and JavaScript. The shared Rust
core is compiled to WebAssembly.

## Requirements

- Rust and `cargo`, for the WebAssembly core.
- `wasm-pack`. `launch.sh` installs it if it is missing.
- Node.js, used only to run the dataset script and the static file server. No
  packages are installed.

## Running it

```bash
./web/launch.sh
```

This builds the WebAssembly module, merges the text packs, and serves the app
on http://localhost:4173.

Accounts, the leaderboard, friends and multiplayer need `typerpunk-server` as
well. See the [local API setup](../docs/development.md#run-the-api-locally).

## Layout

```
src/screens/     one file per screen
src/app.js       screen controller and routing
src/game.js      WebAssembly game lifecycle
src/chart.js     end screen graph
src/stats.js     WPM and accuracy
src/customText.js  importing and chunking your own text
src/languages.js typing vocabularies
src/styles.css   all styling
wasm/            WebAssembly bindings, copied here by launch.sh, gitignored
index.html       entry point
serve.mjs        static file server
```

## Working on it

Reload the page after editing files in `src/`. Run `launch.sh` again after
changing `crates/core` or `crates/wasm` to rebuild the WebAssembly module.

`serve.mjs` sends the Content-Security-Policy. It forbids inline script, so
new code belongs in a file rather than in a `<script>` block.

## Tests

```bash
cd web/tests && python3 run_all.py
```

These drive the real application with Playwright. Both servers must already
be running. See `tests/README.md`.
