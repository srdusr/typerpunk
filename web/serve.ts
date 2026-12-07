const ROOT = new URL('./dist/', import.meta.url);
const PORT = Number(Deno.env.get('PORT')) || 4173;
const HOST = Deno.env.get('HOST') || '127.0.0.1';

const DEV_API_ORIGINS = [
    'http://localhost:8787', 'ws://localhost:8787',
    'http://127.0.0.1:8787', 'ws://127.0.0.1:8787',
].join(' ');
const API_ORIGIN = Deno.env.get('API_ORIGIN') || (PORT === 4173 ? DEV_API_ORIGINS : '');

const SECURITY_HEADERS = {
    'Content-Security-Policy': [
        "default-src 'self'",
        // wasm-unsafe-eval is required to instantiate WebAssembly. It permits
        // WASM compilation only, not eval() or inline script, and the typing
        // engine is a WASM module - without it nothing types at all.
        "script-src 'self' 'wasm-unsafe-eval'",
        "style-src 'self'",
        "font-src 'self'",
        "img-src 'self' data:",
        `connect-src 'self'${API_ORIGIN ? ' ' + API_ORIGIN : ''}`,
        "frame-ancestors 'none'",
        "base-uri 'self'",
        "form-action 'self'",
        "object-src 'none'",
    ].join('; '),
    // Stops a browser second-guessing a declared Content-Type, which is how a
    // served file gets treated as script.
    'X-Content-Type-Options': 'nosniff',
    // frame-ancestors covers this for modern browsers; the header is for the
    // ones that do not implement it.
    'X-Frame-Options': 'DENY',
    'Referrer-Policy': 'strict-origin-when-cross-origin',
    // Nothing here uses any of them.
    'Permissions-Policy': 'geolocation=(), microphone=(), camera=(), payment=(), usb=()',
};

const MIME_TYPES: Record<string, string> = {
    '.html': 'text/html; charset=utf-8',
    '.js': 'text/javascript; charset=utf-8',
    '.mjs': 'text/javascript; charset=utf-8',
    '.css': 'text/css; charset=utf-8',
    '.json': 'application/json; charset=utf-8',
    '.wasm': 'application/wasm',
    '.svg': 'image/svg+xml',
    '.png': 'image/png',
    '.ico': 'image/x-icon',
};

Deno.serve({ hostname: HOST, port: PORT }, async request => {
    const headers = new Headers({ ...SECURITY_HEADERS, 'Cache-Control': 'no-cache' });
    if (request.method !== 'GET' && request.method !== 'HEAD') {
        headers.set('Allow', 'GET, HEAD');
        return new Response(null, { status: 405, headers });
    }

    let path: string;
    try {
        path = decodeURIComponent(new URL(request.url).pathname);
    } catch {
        return new Response(null, { status: 400, headers });
    }
    const parts = path.split('/').filter(Boolean);
    if (parts.some(part => part.startsWith('.') || part.includes('\\') || part.includes('\0'))) {
        return new Response(null, { status: 404, headers });
    }
    if (parts.length === 0) parts.push('index.html');
    const file = new URL(parts.map(encodeURIComponent).join('/'), ROOT);
    const extension = /\.[^.]+$/.exec(parts.at(-1) ?? '')?.[0] ?? '';

    try {
        const body = await Deno.readFile(file);
        headers.set('Content-Type', MIME_TYPES[extension] ?? 'application/octet-stream');
        return new Response(request.method === 'HEAD' ? null : body, { headers });
    } catch (error) {
        if (error instanceof Deno.errors.NotFound || error instanceof Deno.errors.IsADirectory) {
            return new Response(null, { status: 404, headers });
        }
        console.error(error);
        return new Response(null, { status: 500, headers });
    }
});
