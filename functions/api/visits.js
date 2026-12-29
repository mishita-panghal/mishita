const KV_KEY = 'stats:v1';
const PREFERRED_BINDINGS = [
  'VISITS_KV',
  'VISITOR_KV',
  'STATS_KV',
  'ANALYTICS_KV',
  'PAGE_VIEWS_KV',
  'MISHITA_KV',
  'KV',
];

function resolveKvBinding(env) {
  if (!env || typeof env !== 'object') return null;

  for (const name of PREFERRED_BINDINGS) {
    const candidate = env[name];
    if (
      candidate &&
      typeof candidate.get === 'function' &&
      typeof candidate.put === 'function'
    ) {
      return candidate;
    }
  }

  for (const [key, candidate] of Object.entries(env)) {
    if (
      key !== 'ASSETS' &&
      candidate &&
      typeof candidate.get === 'function' &&
      typeof candidate.put === 'function'
    ) {
      return candidate;
    }
  }

  return null;
}

function toSafeCount(value) {
  const num = typeof value === 'number' ? value : Number.parseInt(String(value ?? ''), 10);
  return Number.isSafeInteger(num) && num >= 0 ? num : 0;
}

async function readStats(kv) {
  const stored = await kv.get(KV_KEY, 'json');
  if (!stored || typeof stored !== 'object') {
    return { visitors: 0, pageViews: 0 };
  }
  return {
    visitors: toSafeCount(stored.visitors),
    pageViews: toSafeCount(stored.pageViews),
  };
}

function jsonResponse(payload, status = 200) {
  return new Response(JSON.stringify(payload), {
    status,
    headers: {
      'Content-Type': 'application/json; charset=utf-8',
      'Cache-Control': 'no-store',
      'X-Content-Type-Options': 'nosniff',
      'X-Robots-Tag': 'noindex, nofollow',
    },
  });
}

function isPrefetchRequest(request) {
  const purpose = (
    request.headers.get('sec-purpose') ||
    request.headers.get('purpose') ||
    ''
  ).toLowerCase();
  return purpose.includes('prefetch') || purpose.includes('prerender');
}

async function parseIsNewVisitor(request) {
  const contentLength = Number.parseInt(request.headers.get('content-length') || '0', 10);
  if (Number.isFinite(contentLength) && contentLength > 1024) {
    return false;
  }
  try {
    const body = await request.json();
    return Boolean(body && body.isNewVisitor === true);
  } catch {
    return false;
  }
}

export async function onRequestGet({ env }) {
  const kv = resolveKvBinding(env);
  if (!kv) {
    return jsonResponse({ configured: false, visitors: null, pageViews: null });
  }

  try {
    const stats = await readStats(kv);
    return jsonResponse({ configured: true, ...stats });
  } catch (err) {
    console.error(JSON.stringify({ event: 'kv_read_failed', message: String(err) }));
    return jsonResponse({ configured: false, visitors: null, pageViews: null }, 500);
  }
}

export async function onRequestPost({ request, env }) {
  const kv = resolveKvBinding(env);
  if (!kv) {
    return jsonResponse({ configured: false, visitors: null, pageViews: null });
  }

  let current = { visitors: 0, pageViews: 0 };
  try {
    current = await readStats(kv);
  } catch (err) {
    console.error(JSON.stringify({ event: 'kv_read_failed', message: String(err) }));
    return jsonResponse({ configured: false, visitors: null, pageViews: null }, 500);
  }

  if (isPrefetchRequest(request)) {
    return jsonResponse({ configured: true, ...current });
  }

  const isNewVisitor = await parseIsNewVisitor(request);
  const next = {
    visitors: current.visitors + (isNewVisitor ? 1 : 0),
    pageViews: current.pageViews + 1,
  };

  try {
    await kv.put(KV_KEY, JSON.stringify(next));
    return jsonResponse({ configured: true, ...next });
  } catch (err) {
    console.error(JSON.stringify({ event: 'kv_write_failed', message: String(err) }));
    return jsonResponse({ configured: true, ...current });
  }
}
