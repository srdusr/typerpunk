#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")"

./build.sh

host="${HOST:-127.0.0.1}"
port="${PORT:-4173}"
exec deno run --no-config --no-npm --no-remote \
    --allow-env=HOST,PORT,API_ORIGIN --allow-read=dist --allow-net="$host:$port" serve.ts
