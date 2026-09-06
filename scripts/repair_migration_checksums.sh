#!/usr/bin/env bash
#
# Re-blesses the stored checksum of an applied migration whose file has been
# edited since it ran.
#
# sqlx records SHA-384 over the whole migration file, byte for byte
# (sqlx-core/src/migrate/source.rs reads the file with read_to_string and
# migration.rs hashes sql.as_bytes(); nothing is normalised, so a changed
# comment, a changed line ending or an added BOM all change the checksum).
# On startup it compares each file against the checksum stored in
# _sqlx_migrations and refuses to run if they differ:
#
#     Error: migration 6 was previously applied but has been modified
#
# That is the correct default. It is also unrecoverable for a database that
# holds real data, because the only other way out is to rebuild it. This
# script is the recovery path: it writes the current file's checksum over the
# stored one, for the versions where they disagree.
#
# WHAT THIS DOES NOT DO
#
# It cannot tell a harmless edit from a harmful one. It does not have the
# file as it was when the migration ran, so it cannot diff against it.
# Blessing a checksum tells the database "the current file is what was
# applied here". If the SQL itself changed, that statement is false, and the
# database is now silently out of step with the schema the code expects.
#
# Use it only when the edit is known to be non-semantic - a comment, a
# reformat, a line ending. Otherwise write a new migration.
#
# USAGE
#
#     DATABASE_URL=postgres://... scripts/repair_migration_checksums.sh
#     DATABASE_URL=postgres://... scripts/repair_migration_checksums.sh --yes
#
# Without --yes it only reports. It is idempotent either way: a run with
# nothing to repair changes nothing and exits 0.
#
# It must run BEFORE the new binary is started. The server applies migrations
# on startup and exits on the mismatch, so a service restarted first stays
# down.

set -euo pipefail

MIGRATIONS_DIR="${MIGRATIONS_DIR:-$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)/crates/server/migrations}"
APPLY=no

for arg in "$@"; do
    case "$arg" in
        --yes) APPLY=yes ;;
        --help|-h) sed -n '2,44p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'; exit 0 ;;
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

# psql's own connection-URI support, so nothing here has to parse a URL.
psql_do() {
    psql "$DATABASE_URL" --no-psqlrc --quiet --tuples-only --no-align \
        --set ON_ERROR_STOP=1 "$@"
}

if ! psql_do -c "SELECT 1 FROM _sqlx_migrations LIMIT 1" > /dev/null 2>&1; then
    echo "no _sqlx_migrations table in this database - nothing has been applied yet, so there is nothing to repair."
    exit 0
fi

# One row per applied migration, as version<US>checksum. The separator is
# \x1f rather than a tab because a tab is IFS whitespace: an empty field
# would silently shift every later field one place left.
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

# One transaction: a partial repair leaves the server refusing to start on
# whichever migration was not reached.
{
    echo "BEGIN;"
    printf '%s\n' "${updates[@]}"
    echo "COMMIT;"
} | psql "$DATABASE_URL" --no-psqlrc --quiet --set ON_ERROR_STOP=1

echo "Repaired $mismatched checksum(s). The server can be started now."
