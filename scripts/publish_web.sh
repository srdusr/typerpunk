#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
dest=
publish=no
clean=no
transport=()

while [ $# -gt 0 ]; do
    case "$1" in
        --dest) dest="${2:?missing --dest value}"; shift 2 ;;
        --rsh) transport=(-e "${2:?missing --rsh value}"); shift 2 ;;
        --publish) publish=yes; shift ;;
        --clean) clean=yes; shift ;;
        --help|-h)
            echo "Usage: scripts/publish_web.sh [--clean] [--dest SSH_DEST [--rsh SSH_COMMAND] [--publish]]"
            exit 0 ;;
        *) echo "Unknown argument: $1" >&2; exit 2 ;;
    esac
done

if [ "$clean" = yes ]; then
    cargo clean --manifest-path "$ROOT/Cargo.toml" -p typerpunk-wasm --target wasm32-unknown-unknown --release
fi
"$ROOT/web/build.sh"

if [ -z "$dest" ]; then
    echo "Built $ROOT/web/dist"
elif [ "$publish" = yes ]; then
    rsync -av "${transport[@]}" "$ROOT/web/dist/" "$dest"
else
    rsync -avn "${transport[@]}" "$ROOT/web/dist/" "$dest"
fi
