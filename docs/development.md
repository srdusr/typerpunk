# Development

## Project layout

| Path | Purpose |
| --- | --- |
| `crates/core` | Shared typing and scoring code |
| `crates/tui` | Terminal client |
| `crates/steam` | Bevy desktop client |
| `crates/wasm` | WebAssembly bindings for the browser client |
| `crates/server` | API, WebSockets, and PostgreSQL migrations |
| `web/` | HTML, CSS, JavaScript, and browser tests |
| `data/packs/` | [Source passages](text-packs.md) |

## Run the API locally

Create a PostgreSQL database for TyperPunk. Copy the example configuration:

```sh
cp crates/server/.env.example crates/server/.env
```

Set `DATABASE_URL` in the copy to your local database URL, then run this from
the repository root:

```sh
cargo run --locked -p typerpunk-server
```

The API listens on port 8787 by default. Run `./web/launch.sh` in a second
terminal to use the browser client with the API.

Checkout is optional. A self-hosted instance can leave the Stripe settings
empty and use the typing features without accepting payments. See
[`.env.example`](../crates/server/.env.example) for configuration.

## Change the database schema

SQLx runs new migration files on server startup. It records a checksum for
each applied file, so even a comment edit can stop the next startup. Restore
the applied file and put schema changes in a new migration under
`crates/server/migrations/`.

## Run the tests

Create a separate PostgreSQL database for the server integration tests and set
`TEST_DATABASE_URL` to that database's URL.

```sh
cargo test --locked --workspace --exclude typerpunk-steam
```

CI starts a PostgreSQL service for the integration tests. See the
[browser test guide](../web/tests/README.md) for Playwright.
