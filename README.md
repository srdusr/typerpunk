# TyperPunk

Competitive typing for the terminal and the browser. It has solo practice,
live multiplayer races, code and command drills, and a practice mode that
targets the keys you personally get wrong.

The web client and the terminal client share one Rust core, so both score a
test the same way.

## Contents

- [What it does](#what-it-does)
- [Running it](#running-it)
- [Modes](#modes)
- [Text packs](#text-packs)
- [Server](#server)
- [Deployment](#deployment)
- [Development](#development)
- [Security](#security)
- [Licence](#licence)

## What it does

- Solo tests by word count, by time, or on a fixed passage.
- Live races against other people, or against bots when nobody else is
  around.
- Code and command drills. Each one explains what the line does.
- Practice mode, which generates text weighted toward the characters you
  mistype or hesitate on.
- Custom text. Import your own notes and work through them over several
  sittings.
- Accounts, personal bests, a leaderboard, and friends.

## Running it

You need Rust and Node.js. The web client also needs `wasm-pack`, which
`web/launch.sh` installs if it is missing.

### Web client

```bash
./web/launch.sh
```

This builds the WebAssembly core, merges the text packs, and serves the app
on http://localhost:4173. There is no bundler and no npm dependency tree.
Edit a file under `web/src/` and reload the page.

The multiplayer, account and leaderboard features need the server as well.
See [Server](#server).

### Terminal client

```bash
cargo run --package typerpunk-tui
```

`./install.sh` builds it and puts it on your path.

## Modes

| Mode | What it types |
| --- | --- |
| Random | A passage from any pack |
| Words | A fixed number of common words |
| Timed | As many words as you can before the clock runs out |
| Zen | No timer and no word limit |
| Practice | Words weighted toward your own weak keys |
| Custom | Text you import: a file, pasted text, or a note from an Obsidian vault |
| Lyrics | The song currently playing on Spotify |

Alongside those are the text packs, listed below.

Sixteen typing languages are available for the generated-word modes. This
sets the vocabulary you type, not the language of the interface. The
interface is English only.

## Text packs

`data/packs/*.json` holds the passages. Each entry looks like this:

```json
{
  "category": "quotes",
  "content": "The best way out is always through.",
  "attribution": "Robert Frost"
}
```

`attribution` is optional. Leave it out for original prose rather than
inventing a source. Code entries take two more fields:

```json
{
  "category": "shell",
  "language": "shell",
  "content": "awk -F: '{print $1, $7}' /etc/passwd",
  "attribution": "awk",
  "explanation": "-F sets the field separator."
}
```

`language` is one of `javascript`, `python`, `rust`, `clike` or `shell`, and
selects the syntax highlighting. `explanation` is shown while you type in
single player, and after the race in multiplayer.

After editing a pack, rebuild the merged dataset:

```bash
node scripts/merge_packs.js
```

This writes `texts.json` and `web/src/data/texts.json`.

Passages must be a single line. The typing input is one line, so a passage
containing a newline cannot be finished.

### Community submissions

Signed-in users can submit passages from the Contribute screen. Nothing
reaches other players until a moderator approves it. Approved passages are
served from the database and merged over the bundled packs when the client
starts.

To fold approved submissions back into the repository:

```bash
node scripts/export_approved.js http://localhost:8787
node scripts/merge_packs.js
```

The first administrator is named by `TYPERPUNK_ADMIN_USERNAME` at startup.
Administrators appoint moderators from the Contribute screen.

## Server

`typerpunk-server` provides accounts, stats, the leaderboard, friends,
multiplayer rooms and the Spotify integration. It needs PostgreSQL.

```bash
sudo -u postgres createuser --pwprompt typerpunk
sudo -u postgres createdb -O typerpunk typerpunk
sudo -u postgres createdb -O typerpunk typerpunk_test

cp crates/server/.env.example crates/server/.env
cargo run --package typerpunk-server
```

Migrations run at startup. Configuration is by environment variable; see
`crates/server/.env.example` for the full list.

### Editing a migration that has already run

Do not. sqlx stores SHA-384 over each migration file, byte for byte, and
compares it at startup. Any edit to a file that has already been applied -
including a comment, a reformat or a change of line endings - stops the
server:

```
Error: migration 6 was previously applied but has been modified
```

A database with no data can be rebuilt. One with real data cannot, so there
is a recovery path:

```bash
DATABASE_URL=postgres://... scripts/repair_migration_checksums.sh        # report
DATABASE_URL=postgres://... scripts/repair_migration_checksums.sh --yes  # write
```

It writes the current file's checksum over the stored one, for the versions
where they disagree, in one transaction. It is idempotent.

Two rules for using it:

- Run it **before** starting the new binary. The server applies migrations
  at startup and exits on the mismatch, so a service restarted first stays
  down.
- Use it only when the edit is non-semantic. The script cannot see the file
  as it was when the migration ran, so it cannot tell a comment change from
  a schema change. Blessing a checksum after a real SQL change leaves the
  database silently out of step with the code. Write a new migration
  instead.

To decide that, find the commit that edited the files and confirm it changed
nothing but comments:

```bash
git show <commit> --unified=0 --format= -- crates/server/migrations/ \
  | grep -E '^[+-]' | grep -vE '^(\+\+\+|---)' \
  | awk '{l=substr($0,2); gsub(/^[ \t]+/,"",l); if (l !~ /^-/ && l != "") bad++} END {print bad+0}'
```

A count of zero means every changed line was a SQL comment. Then check that
the script's report lists exactly the versions that commit touched and no
others. A version in the report that the commit did not touch means
something else edited an applied migration, and that is the case where the
deploy stays stopped.

Worked examples, so the shape is clear. Commit `93e52a1` changed all twelve
of migrations 6 to 17, 160 lines, every one a comment. Three real databases
came out of that differently:

- The development database had applied migration 6 before the commit and 7
  to 17 after it, from the already-corrected files. It reported **one**
  stale checksum.
- The production database was created 16 minutes after the commit landed,
  so every migration was applied from corrected files. It reported
  **zero**, and needed nothing.
- A database that had applied all twelve before the commit would report
  **twelve**.

All three are correct. The number to check is never a fixed one: it is
"exactly the versions that commit touched, given what this database had
already applied at the time". A version in the report that the commit did
not touch is the signal to stop.

| Variable | Purpose |
| --- | --- |
| `DATABASE_URL` | PostgreSQL connection string |
| `PORT` | Listen port, default 8787 |
| `FRONTEND_ORIGIN` | Origin allowed by CORS |
| `COOKIE_SECURE` | Set to 1 behind TLS |
| `TYPERPUNK_ENV` | Set to `production` to enforce the checks below |
| `TYPERPUNK_ADMIN_USERNAME` | Account to make an administrator at startup |
| `TEXTS_JSON_PATH` | Dataset the race passages come from |
| `SPOTIFY_CLIENT_ID` | Spotify application ID, for Lyrics mode |
| `SPOTIFY_CLIENT_SECRET` | Spotify application secret |
| `SPOTIFY_REDIRECT_URI` | Where Spotify returns the browser; must match the dashboard exactly |
| `STRIPE_SECRET_KEY` | Stripe API key, for the store |
| `STRIPE_WEBHOOK_SECRET` | Signing secret for the Stripe webhook |

### Typing your own notes

Custom mode takes a file, pasted text, subtitles (`.srt`, `.vtt`) or lyrics
(`.lrc`). **Choose vault** opens an Obsidian vault, or any folder of markdown,
and lists the notes in it to pick one.

Everything stays on the device. The files are read in the page and nothing is
uploaded. `.obsidian`, `.trash` and any other dot-folder are skipped, so vault
configuration and deleted notes are never offered as something to type.

Obsidian's own syntax is handled rather than typed verbatim. YAML frontmatter
and `%%comments%%` are dropped, `[[wikilinks]]` become their alias or the note
name, `![[embeds]]` are removed because the content they refer to is in
another file, and callout markers, `==highlights==`, task checkboxes,
standalone `#tags` and `^block-ids` are stripped. A number written `#12` is
left alone: Obsidian does not treat an all-digit tag as a tag either.

A long note is split into segments and keeps your place between visits, so a
set of notes can be worked through over several sittings.

### Publishing the web client

```bash
scripts/publish_web.sh --dest user@host:/var/www/typerpunk.com/site --publish
```

Add `--rsh` when the host does not answer SSH on port 22. The port below is a placeholder - this file is public, and a deployment's real SSH port does not belong in it:

```bash
scripts/publish_web.sh --rsh 'ssh -p 2222' \
  --dest user@host:/var/www/typerpunk.com/site --publish
```

Use this rather than copying `web/` by hand. The browser does not run the
JavaScript alone: the typing engine is WebAssembly built from `crates/core`,
and `/web/wasm` is in `.gitignore`, so it is never committed. A hand copy
publishes whatever wasm is in that directory - stale on a working copy,
absent on a clean checkout. Neither fails loudly, and a fix made in Rust is
simply not there.

The script merges the text packs, builds the wasm, copies it in, refuses if
the built engine is older than the Rust it came from, and only then
publishes. Without `--publish` it does rsync's own dry run and writes
nothing. It never deletes at the destination.

### Lyrics mode (Spotify)

**Lyrics mode is off.** `LYRICS_ENABLED` in `web/src/screens/lyricsScreen.js`
is `false`, so the screen says it is unfinished instead of offering a
connection that cannot work. Set it to `true` to turn the real flow back on;
nothing else has to change.

It is off because of the account, not the code. Spotify's Web API refuses
every call, `/v1/me` included, with "Active premium subscription required for
the owner of the app", and it tests the tier of whoever owns the application
rather than the listener. On a free account the flow gets past the 501 that a
missing client ID gives you and then returns 403 for every user. Credentials
do not fix it; only the app owner holding Premium does. Measured against the
live API, not inferred.

The rest of this section is what to do once that changes.

Lyrics mode types the song you are playing. It needs a Spotify application,
which is free and takes a few minutes. Without one the endpoints return 501
and the mode says so rather than failing quietly.

1. Create an app at https://developer.spotify.com/dashboard. Any name.
2. Copy its Client ID and Client secret into `SPOTIFY_CLIENT_ID` and
   `SPOTIFY_CLIENT_SECRET`.
3. Add a Redirect URI to the app. For development that is
   `http://localhost:8787/api/spotify/callback`. For a deployment it is your
   own origin with the same path, and `SPOTIFY_REDIRECT_URI` must be set to
   the identical string. Spotify compares the two character for character.
4. Restart the server. `/api/spotify/login` stops returning 501.

The app asks Spotify only for what is playing. Lyrics come from lrclib.net,
which needs no account. Neither call reaches the browser directly: both are
proxied, so the Content-Security-Policy stays closed to third-party hosts.

### Store

The store sells cosmetics and a supporter subscription. Checkout is hosted by
Stripe: the buyer is redirected there, pays there, and returns. No card
details reach this server.

Nothing is granted at checkout. Stripe calls `/api/billing/webhook` when the
payment succeeds, the server verifies the signature, and only then does the
item appear. Set both Stripe variables. With either one missing, the store
still displays but every checkout answers 501.

Prices come from the `cosmetics`, `bundles` and `merch` tables. The client
sends an item id, never an amount.

Shirts, mugs and deskmats are sold from the same store. These need an address,
which Stripe collects on its own checkout page, so no postal detail is entered
on this site. Postage is charged as a separate line so the buyer can see it.

A physical order unlocks nothing. It records an obligation to pack and post
something. `/api/admin/orders` lists what has been paid for and not yet sent,
with the address, and the Contribute screen shows the same list to an
administrator. Mark an order posted there once it goes out. Nothing emails
the buyer; that is still a manual step.

Shipping is limited to the countries in `SHIPPING_COUNTRIES` in
`crates/server/src/billing.rs`. Add to that list only where you are willing to
post and handle returns.

## Deployment

Put a reverse proxy in front. Serve `web/` as static files and route
`/api/*` and `/ws/*` to the server. That makes the API same-origin, so no
CORS configuration is needed in the browser.

Set `TYPERPUNK_ENV=production`. The server then refuses to start if:

- `COOKIE_SECURE` is not 1, which would send the session cookie in clear.
- `DATABASE_URL` is still the development default.
- `FRONTEND_ORIGIN` is `http://` on a host that is not local.

A warning in a log nobody reads is not a safeguard, so these are refusals
rather than warnings.

Terminate TLS at the proxy and send HSTS from there. The application sets the
other security headers itself.

### Secrets

Every setting is read from the environment. Copy `crates/server/.env.example`
to `crates/server/.env` for local work. That file is gitignored and is the
only place a password or a client secret belongs.

In production, prefer real environment variables to a file on disk. A systemd
unit can take them from `EnvironmentFile=`, with the file owned by root and
mode 600:

```ini
[Service]
EnvironmentFile=/etc/typerpunk/env
ExecStart=/usr/local/bin/typerpunk-server
User=typerpunk
```

Container runtimes and hosting platforms have their own secret stores. The
server reads plain environment variables in every case, so nothing in the
application changes.

Do not put a secret in `.env.example`, in a commit message, or in an issue.
If one is exposed, rotate it: change the database password, restart the
server, and invalidate sessions by clearing the `sessions` table.

The first administrator is created by setting `TYPERPUNK_ADMIN_USERNAME` to an
account that has already registered. Unset it afterwards. It exists to create
the first administrator and to recover if the last one is removed.

## Development

```bash
cargo test --workspace --exclude typerpunk-steam    # Rust
cd web/tests && python3 run_all.py                  # browser
```

The browser tests drive the real application with Playwright. They need both
servers running; see `web/tests/README.md`.

`crates/steam` is a Bevy desktop client and is excluded from the default test
run because it is slow to build.

Repository layout:

```
crates/core      typing engine, shared by every client
crates/wasm      WebAssembly bindings for the web client
crates/tui       terminal client
crates/server    HTTP and WebSocket server
crates/steam     desktop client (Bevy)
web/             web client, no build step
data/packs/      text packs
scripts/         dataset tools
```

### Terminal client parity

The terminal client has accounts, the leaderboard and friends. Multiplayer
racing is on hold there: it needs a WebSocket client and a live-updating race
view, which is close to the size of the whole web multiplayer build.

## Security

- Passwords are hashed with Argon2. Sessions are HttpOnly, SameSite=Lax
  cookies, and Secure when `COOKIE_SECURE` is set.
- Every query is parameterised. Every value rendered into the page is
  escaped, including imported file content and file names.
- Custom text is read in the browser and never uploaded.
- The Spotify and lyrics endpoints have fixed upstream hosts, so neither can
  be pointed elsewhere. Both are rate limited.
- The client sends a Content-Security-Policy that forbids inline script.
- Dependencies are checked against the OSV database. The server build has no
  known advisories.

Report a security problem by opening an issue, or privately if it is
exploitable.

## Licence

MIT. See [LICENSE](LICENSE).
