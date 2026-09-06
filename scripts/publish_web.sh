#!/usr/bin/env bash
#
# Builds the web client and publishes it, as one step.
#
# WHY THIS EXISTS
#
# The browser does not run the JavaScript alone. The typing engine is
# WebAssembly compiled from crates/core, and `/web/wasm` is in .gitignore, so
# it is never committed. Copying `web/` to a host therefore publishes
# whatever wasm happens to be in that directory - stale on a working copy,
# absent on a clean checkout. Neither fails loudly. A fix made in Rust simply
# is not there, and the page looks fine.
#
# Doing the build and the copy as two remembered steps is what invites that.
# This is the one step.
#
# USAGE
#
#     scripts/publish_web.sh                          # build, then report
#     scripts/publish_web.sh --dest user@host:/path   # build, then dry run
#     scripts/publish_web.sh --dest user@host:/path --publish
#
# --rsh passes a transport to rsync, for a host that does not answer on port
# 22. rsync's own RSYNC_RSH variable works too and is respected either way;
# this exists so the port is visible at the call site rather than being an
# environment variable somebody has to remember. The port here is a
# placeholder: this file is public, so a real deployment's SSH port belongs
# in the deploy runbook, not in it.
#
#     scripts/publish_web.sh --rsh 'ssh -p 2222' \
#       --dest user@host:/var/www/example/site --publish
#
# Publishing never happens without --publish. With --dest and no --publish
# you get rsync's own dry run, which lists every file it would write.
#
# --clean forces a cold wasm rebuild. Slower, and the honest choice when a
# build is going somewhere real.
#
# Nothing here deletes anything at the destination. Adding --delete to the
# rsync would make an out-of-date --dest wipe a live web root, and that is not
# a mistake worth leaving available.

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DEST=""
PUBLISH=no
CLEAN=no
RSH=""

while [ $# -gt 0 ]; do
    case "$1" in
        --dest) DEST="${2:-}"; shift 2 ;;
        --publish) PUBLISH=yes; shift ;;
        --clean) CLEAN=yes; shift ;;
        --rsh) RSH="${2:-}"; shift 2 ;;
        --help|-h) sed -n '2,32p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'; exit 0 ;;
        *) echo "unknown argument: $1" >&2; exit 2 ;;
    esac
done

for tool in wasm-pack node rsync; do
    if ! command -v "$tool" > /dev/null; then
        echo "$tool is not installed." >&2
        exit 2
    fi
done

echo "== dataset =="
node "$ROOT/scripts/merge_packs.js"

echo "== wasm =="
cd "$ROOT/crates/wasm"
if [ "$CLEAN" = yes ]; then
    rm -rf pkg target
fi
wasm-pack build --target web --release

mkdir -p "$ROOT/web/wasm"
cp pkg/typerpunk_wasm.js "$ROOT/web/wasm/"
cp pkg/typerpunk_wasm_bg.wasm "$ROOT/web/wasm/"

if [ -f "$ROOT/texts.json" ]; then
    mkdir -p "$ROOT/web/src/data"
    cp "$ROOT/texts.json" "$ROOT/web/src/data/texts.json"
fi

# The engine must be newer than the Rust it is built from. In the normal
# path the build above has just made it so, and this says nothing. It earns
# its place when the build did not really happen and still reported success -
# wasm-pack leaving an older pkg/ in place, or someone editing this script to
# skip the build for speed. Those are the ways a stale engine ships without
# an error, which is the whole failure this script exists to prevent.
cd "$ROOT"
newest_source="$(find crates/core/src crates/wasm/src -name '*.rs' -newer web/wasm/typerpunk_wasm_bg.wasm -print -quit)"
if [ -n "$newest_source" ]; then
    echo "the built wasm is older than $newest_source - the build did not take" >&2
    exit 1
fi
echo "wasm built: $(du -h web/wasm/typerpunk_wasm_bg.wasm | cut -f1)"

# What a host serves. serve.mjs is the development server, launch.sh is a
# developer's entry point and tests/ is the suite - none of them belong on a
# web root.
EXCLUDES=(--exclude serve.mjs --exclude launch.sh --exclude 'tests/' --exclude 'README.md')

# An empty array rather than an empty string, so rsync is not handed a stray
# argument when no transport was asked for.
RSH_ARGS=()
if [ -n "$RSH" ]; then
    RSH_ARGS=(-e "$RSH")
fi

if [ -z "$DEST" ]; then
    echo
    echo "Built. No --dest given, so nothing was published."
    echo "Publishable tree is $ROOT/web (excluding serve.mjs, launch.sh, tests/, README.md)."
    exit 0
fi

if [ "$PUBLISH" = yes ]; then
    echo "== publishing to $DEST =="
    rsync -av "${RSH_ARGS[@]}" "${EXCLUDES[@]}" "$ROOT/web/" "$DEST/"
    echo "Published."
else
    echo "== dry run to $DEST (nothing written) =="
    rsync -avn "${RSH_ARGS[@]}" "${EXCLUDES[@]}" "$ROOT/web/" "$DEST/"
    echo
    echo "Dry run only. Re-run with --publish to write these files."
fi
