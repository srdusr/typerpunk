#!/usr/bin/env bash
#
# Usage: DATABASE_URL=postgres://... scripts/repair_migration_checksums.sh [--yes]
#
# Compare applied SQLx migration checksums with the current SQL files.
# The default reports differences. --yes updates the stored checksums.
#
# Before using --yes, verify the original and current SQL have the same
# effect. A checksum update does not apply SQL or repair the schema.
# For schema changes, restore the original file and add a new migration.
set -euo pipefail

MIGRATIONS_DIR="${MIGRATIONS_DIR:-$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)/crates/server/migrations}"
APPLY=no

for arg in "$@"; do
    case "$arg" in
        --yes) APPLY=yes ;;
        --help|-h) sed -n '2,/^set -euo/{ /^set -euo/d; p; }' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'; exit 0 ;;
        *) echo "unknown argument: $arg" >&2; exit 2 ;;
    esac
done

if [ -z "${DATABASE_URL:-}" ]; then
    echo "DATABASE_URL is not set." >&2
    exit 2
fi

if [ ! -d "$MIGRATIONS_DIR" ]; then
    echo "no migrations directory at $MIGRATIONS_DIR" >&2
    exit 2
fi

psql_do() {
    psql "$DATABASE_URL" --no-psqlrc --quiet --tuples-only --no-align \
        --set ON_ERROR_STOP=1 "$@"
}

migration_table="$(psql_do -c "SELECT to_regclass('_sqlx_migrations')")"
if [ -z "$migration_table" ]; then
    echo "no _sqlx_migrations table in this database - nothing has been applied yet, so there is nothing to repair."
    exit 0
fi

# Separate fields with US (0x1f) to preserve empty fields.
stored="$(psql_do -F $'\x1f' -c "SELECT version, encode(checksum, 'hex') FROM _sqlx_migrations")"

mismatched=0
checked=0
declare -a updates=()

for file in "$MIGRATIONS_DIR"/*.sql; do
    [ -e "$file" ] || continue
    base="$(basename "$file")"
    # sqlx splits the filename once on "_" and parses the first part as the
    # version, so "0006_cosmetics.sql" is version 6.
    prefix="${base%%_*}"
    case "$prefix" in
        ''|*[!0-9]*) echo "skipping $base: no numeric version prefix" >&2; continue ;;
    esac
    version=$((10#$prefix))

    actual="$(sha384sum "$file" | cut -d' ' -f1)"

    line="$(printf '%s\n' "$stored" | awk -F'\x1f' -v v="$version" '$1 == v { print $2 }')"
    if [ -z "$line" ]; then
        echo "  $base: not applied to this database, skipping"
        continue
    fi

    checked=$((checked + 1))
    if [ "$line" = "$actual" ]; then
        continue
    fi
    mismatched=$((mismatched + 1))
    echo "  $base (version $version): stored ${line:0:16}... != file ${actual:0:16}..."
    updates+=("UPDATE _sqlx_migrations SET checksum = decode('$actual', 'hex') WHERE version = $version;")
done

echo
echo "$checked applied migration(s) checked, $mismatched with a changed file."

if [ "$mismatched" -eq 0 ]; then
    echo "Nothing to repair."
    exit 0
fi

if [ "$APPLY" != yes ]; then
    echo
    echo "Re-run with --yes to write these checksums, but only if you know the"
    echo "changes are non-semantic. Read the note at the top of this file first."
    exit 1
fi

# Apply all checksum updates in one transaction.
{
    echo "BEGIN;"
    printf '%s\n' "${updates[@]}"
    echo "COMMIT;"
} | psql "$DATABASE_URL" --no-psqlrc --quiet --set ON_ERROR_STOP=1

echo "Repaired $mismatched checksum(s). The server can be started now."
