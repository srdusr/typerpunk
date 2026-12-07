interface Passage {
    category: string;
    content: string;
    attribution?: string;
    language?: string;
}

const packs = new URL('../data/packs/', import.meta.url);
const base = (Deno.args[0] || Deno.env.get('TYPERPUNK_API') || 'http://localhost:8787').replace(/\/$/, '');

async function main() {
    const res = await fetch(`${base}/api/texts`);
    if (!res.ok) throw new Error(`${base}/api/texts returned ${res.status}`);
    const items = await res.json();
    if (!Array.isArray(items) || items.length === 0) {
        console.log('no approved submissions to export');
        return;
    }

    // Grouped by category so an export lands in the same shape as a hand
    // written pack, and a reviewer can read the diff.
    const byCategory = new Map<string, Passage[]>();
    for (const item of items) {
        if (typeof item?.content !== 'string' || typeof item.category !== 'string' || !/^[a-z0-9-]+$/.test(item.category)) continue;
        const entry: Passage = { category: item.category, content: item.content };
        if (item.attribution) entry.attribution = item.attribution;
        if (item.language) entry.language = item.language;
        const entries = byCategory.get(item.category) ?? [];
        entries.push(entry);
        byCategory.set(item.category, entries);
    }

    let written = 0;
    for (const [category, entries] of byCategory) {
        // Sorted by content so re-exporting produces the same file rather than
        // a reordered one, which would make every diff unreadable.
        entries.sort((a, b) => a.content.localeCompare(b.content));
        const filename = `community-${category}.json`;
        await Deno.writeTextFile(new URL(filename, packs), JSON.stringify(entries, null, 2) + '\n');
        console.log(`  data/packs/${filename}: ${entries.length}`);
        written += entries.length;
    }
    console.log(`exported ${written} approved passages`);
}

main().catch(err => {
    console.error('export failed:', err);
    Deno.exit(1);
});
