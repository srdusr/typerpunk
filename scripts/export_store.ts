const databaseUrl = Deno.env.get('DATABASE_URL')
    || 'postgresql://typerpunk:typerpunk@localhost/typerpunk';

function query(sql: string) {
    const result = new Deno.Command('psql', {
        args: [databaseUrl, '-X', '-v', 'ON_ERROR_STOP=1', '-At', '-c', sql],
        stderr: 'inherit',
    }).outputSync();
    if (!result.success) throw new Error(`psql exited with status ${result.code}`);
    return JSON.parse(new TextDecoder().decode(result.stdout).trim() || '[]');
}

const cosmetics = query(`
    SELECT COALESCE(json_agg(row_to_json(c) ORDER BY c.category, c.price_cents), '[]'::json)
    FROM (SELECT id, name, category, price_cents, value FROM cosmetics) c`);

const bundles = query(`
    SELECT COALESCE(json_agg(b ORDER BY b.sort_order), '[]'::json) FROM (
        SELECT b.id, b.name, b.description, b.price_cents, b.sort_order,
               COALESCE(SUM(c.price_cents), 0)::int AS full_price_cents,
               COALESCE(ARRAY_AGG(c.id ORDER BY c.id)
                        FILTER (WHERE c.id IS NOT NULL), '{}') AS items
        FROM bundles b
        LEFT JOIN bundle_items bi ON bi.bundle_id = b.id
        LEFT JOIN cosmetics c ON c.id = bi.cosmetic_id
        GROUP BY b.id, b.name, b.description, b.price_cents, b.sort_order
    ) b`);

const merch = query(`
    SELECT COALESCE(json_agg(m ORDER BY m.sort_order), '[]'::json) FROM (
        SELECT id, name, description, price_cents, shipping_cents, kind, variants, sort_order
        FROM merch WHERE available
    ) m`);

for (const row of [...bundles, ...merch]) delete row.sort_order;

const out = new URL('../web/src/data/store.json', import.meta.url);
Deno.writeTextFileSync(out, JSON.stringify({ cosmetics, bundles, merch }, null, 2) + '\n');
console.log(`Wrote ${cosmetics.length} cosmetics, ${bundles.length} bundles and ${merch.length} merch items to ${out}`);
