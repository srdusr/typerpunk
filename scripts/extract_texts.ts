// Import text from local HTML snapshots into a source pack.
const SIMILAR_DIR = Deno.args[0]?.replace(/\/$/, '') || 'similar';
const OUTPUT = new URL('../data/packs/imported.json', import.meta.url);

const CONTENT_TAGS = ['p', 'article', 'main', 'section'];

function findHtmlFiles(dir: string): string[] {
    const results: string[] = [];
    let entries;
    try {
        entries = [...Deno.readDirSync(dir)].sort((a, b) => a.name.localeCompare(b.name));
    } catch {
        return results;
    }
    for (const entry of entries) {
        const full = `${dir}/${entry.name}`;
        if (entry.isDirectory) {
            results.push(...findHtmlFiles(full));
        } else if (entry.isFile && entry.name.toLowerCase().endsWith('.html')) {
            results.push(full);
        }
    }
    return results;
}

function stripBoilerplateTags(html: string) {
    return html.replace(/<(script|style|nav|footer|header|noscript)[^>]*>[\s\S]*?<\/\1>/gi, ' ');
}

function decodeEntities(text: string) {
    return text
        .replace(/&nbsp;/g, ' ')
        .replace(/&amp;/g, '&')
        .replace(/&lt;/g, '<')
        .replace(/&gt;/g, '>')
        .replace(/&quot;/g, '"')
        .replace(/&#39;/g, "'");
}

function extractTagText(html: string, tag: string) {
    const regex = new RegExp(`<${tag}[^>]*>([\\s\\S]*?)<\\/${tag}>`, 'gi');
    const out = [];
    let match;
    while ((match = regex.exec(html)) !== null) {
        const text = decodeEntities(match[1].replace(/<[^>]+>/g, ' '));
        out.push(text);
    }
    return out;
}

function isLikelyVisibleText(text: string) {
    const t = text.replace(/\s+/g, ' ').trim();
    if (!t) return false;
    if (t.length < 60) return false; // avoid too-short snippets
    // avoid nav/footer boilerplate
    if (/©|copyright|cookie|privacy|terms|policy|subscribe|sign in|login|menu|footer|header/i.test(t)) return false;
    return true;
}

function splitIntoParagraphs(text: string) {
    const blocks = text
        .split(/\n\s*\n|\r\n\r\n/)
        .map(s => s.replace(/\s+/g, ' ').trim())
        .filter(Boolean);
    const paras = [];
    for (const b of blocks) {
        if (b.length <= 400) {
            paras.push(b);
        } else {
            let start = 0;
            while (start < b.length) {
                const end = Math.min(start + 350, b.length);
                const slice = b.slice(start, end);
                const lastPeriod = slice.lastIndexOf('. ');
                const lastComma = slice.lastIndexOf(', ');
                const cut = lastPeriod > 150 ? lastPeriod + 1 : (lastComma > 150 ? lastComma + 1 : slice.length);
                paras.push(slice.slice(0, cut).trim());
                start += cut;
            }
        }
    }
    return paras;
}

try {
    const htmlFiles = findHtmlFiles(SIMILAR_DIR);
    const items = [];
    const seen = new Set();

    for (const file of htmlFiles) {
        const rel = file.slice(SIMILAR_DIR.length + 1);
        const parts = rel.split('/');
        const category = parts[0]?.replace(/\W+/g, '').toLowerCase() || 'general';
        const attribution = `similar/${rel}`;

        const html = stripBoilerplateTags(Deno.readTextFileSync(file));
        const textBits = [];
        for (const tag of CONTENT_TAGS) {
            for (const text of extractTagText(html, tag)) {
                if (isLikelyVisibleText(text)) textBits.push(text);
            }
        }

        const combined = textBits.join('\n\n');
        if (!combined.trim()) continue;

        const paras = splitIntoParagraphs(combined)
            .map(s => s.replace(/\s+/g, ' ').trim())
            .filter(s => s.length >= 80 && s.length <= 400);

        for (const content of paras) {
            const key = content.toLowerCase();
            if (seen.has(key)) continue;
            seen.add(key);
            items.push({ category, content, attribution });
        }
    }

    if (items.length === 0) {
        console.log('No passages found.');
    } else {
        const pack = items.slice(0, 5000);
        Deno.writeTextFileSync(OUTPUT, JSON.stringify(pack, null, 2) + '\n');
        console.log(`Wrote ${pack.length} passages to ${OUTPUT}`);
    }
} catch (err) {
    console.error('extract_texts failed:', err);
    Deno.exit(1);
}
