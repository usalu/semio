import assert from 'node:assert/strict';
import { readFile, realpath } from 'node:fs/promises';
import { resolve, sep } from 'node:path';

const valid = path => typeof path === 'string' && path.startsWith('/poc/') && !/[?#%\\]/.test(path) && !path.split('/').some(part => part === '.' || part === '..');
export function classifyPreviewResponseV1(path, closure) {
  const normalized = path === '/poc/' ? '/poc/index.html' : path;
  if (closure.includes(normalized)) return { kind: 'startup', path: normalized };
  if (normalized === '/poc/🔣️site.json') return { kind: 'listing', path: normalized };
  if (normalized === '/poc/sw.js') return { kind: 'worker-update', path: normalized };
  return { kind: 'unrelated', path: normalized };
}
export function selectWarmOnlyFontV1(closure, initialPaths) {
  assert(closure.every(valid), 'invalid closure path');
  const initial = new Set(initialPaths);
  const result = closure.find(path => /\.woff2?$/i.test(path) && !initial.has(path));
  assert(result, 'no unfetched startup font in B closure');
  return result;
}
async function stageFiles(stage) {
  assert(stage.identity && Array.isArray(stage.closure) && stage.closure.length);
  assert(stage.closure.every(valid));
  assert.equal(new Set(stage.closure).size, stage.closure.length);
  const root = await realpath(stage.dir), files = new Map();
  for (const path of stage.closure) {
    const file = await realpath(resolve(root, path.slice(5)));
    assert(file.startsWith(root + sep));
    files.set(path, await readFile(file));
  }
  assert(files.has('/poc/index.html'));
  return files;
}
async function verifyCache(page, cacheName, files) {
  assert.equal(typeof cacheName, 'string');
  const rows = await page.evaluate(async ({ cacheName, paths }) => {
    if (!(await caches.keys()).includes(cacheName)) return paths.map(path => ({ path }));
    const cache = await caches.open(cacheName);
    return Promise.all(paths.map(async path => {
      const response = await cache.match(new URL(path, location.origin).href);
      return response ? { path, status: response.status, bytes: Array.from(new Uint8Array(await response.arrayBuffer())) } : { path };
    }));
  }, { cacheName, paths: [...files.keys()] });
  for (const row of rows) {
    assert.equal(row.status, 200, 'missing cache response ' + row.path);
    assert(Buffer.from(row.bytes).equals(files.get(row.path)), 'incorrect cache bytes ' + row.path);
  }
}

export async function witnessFailedPreviewUpdateV1({ server, context, page, stages, adapter }) {
  assert.notEqual(stages.A.identity, stages.B.identity, 'stage identities must differ');
  const [a, b] = await Promise.all([stageFiles(stages.A), stageFiles(stages.B)]);
  server.select('A');
  await page.addInitScript(() => {
    window.__previewWitnessChanges = 0;
    navigator.serviceWorker.addEventListener('controllerchange', () => window.__previewWitnessChanges++);
  });
  const renderedFonts = new Set();
  const onRequest = request => {
    if (request.resourceType() !== 'font') return;
    const url = new URL(request.url());
    if (url.origin === server.origin) renderedFonts.add(decodeURIComponent(url.pathname));
  };
  page.on('request', onRequest);
  try { await page.goto(server.origin + '/poc/?locale=de', { waitUntil: 'load' }); await page.evaluate(() => document.fonts.ready); }
  finally { page.off('request', onRequest); }
  assert.equal(await page.locator('meta[name="semio-trial-identity"]').getAttribute('content'), stages.A.identity);
  const width = page.getByRole('slider', { name: 'Breite', exact: true });
  assert.equal(await width.inputValue(), '30');
  await width.press('ArrowRight');
  assert.equal(await width.inputValue(), '31');
  const font = selectWarmOnlyFontV1(stages.B.closure, [...renderedFonts]);
  const ready = await adapter.prepareA({ page, context, server, stage: stages.A });
  assert.equal(ready.outcome, 'complete');
  await verifyCache(page, ready.cacheName, a);
  assert(await page.evaluate(() => !!navigator.serviceWorker.controller), 'online A must already have a controller');
  await page.evaluate(() => { window.__previewWitnessController = navigator.serviceWorker.controller; window.__previewWitnessChanges = 0; });
  server.select('B');
  server.setFault({ build: 'B', path: font, kind: 'status', status: 503 });
  const before = server.hits().length;
  try {
    const failed = await adapter.warmB({ page, context, server, stage: stages.B, font });
    assert.equal(failed.outcome, 'failed', 'adapter must observe actual failed warm');
    assert(server.hits().slice(before).some(hit => hit.build === 'B' && hit.path === font && hit.status === 503), 'warm never hit the injected failure');
    assert.equal(await width.inputValue(), '31');
    assert(await page.evaluate(() => navigator.serviceWorker.controller === window.__previewWitnessController && window.__previewWitnessChanges === 0), 'online controller changed');
    await verifyCache(page, ready.cacheName, a);
    const probe = await context.newPage();
    const responses = [];
    probe.on('response', response => {
      const url = new URL(response.url());
      if (url.origin !== server.origin || !url.pathname.startsWith('/poc/')) return;
      responses.push((async () => ({ path: decodeURIComponent(url.pathname), status: response.status(), worker: response.fromServiceWorker(), bytes: await response.body() }))());
    });
    try {
      await context.setOffline(true);
      await probe.goto(server.origin + '/poc/?locale=de', { waitUntil: 'load' });
      assert.equal(await probe.locator('meta[name="semio-trial-identity"]').getAttribute('content'), stages.A.identity);
      await probe.evaluate(() => document.fonts.ready);
      const actual = await Promise.all(responses);
      const listing = await readFile(resolve(stages.A.dir, '🔣️site.json'));
      const ignored = [];
      assert(actual.some(row => row.path === '/poc/'));
      assert(actual.some(row => row.path.endsWith('.js')));
      assert(actual.some(row => row.path.endsWith('.css')));
      for (const row of actual) {
        const { kind, path } = classifyPreviewResponseV1(row.path, stages.A.closure);
        if (kind === 'worker-update') { ignored.push({ path, status: row.status }); continue; }
        assert.notEqual(kind, 'unrelated', 'unrelated offline preview response: ' + path);
        assert.equal(row.status, 200);
        assert(row.worker, 'offline response not from worker: ' + path);
        assert(row.bytes.equals(kind === 'listing' ? listing : a.get(path)), 'offline response differs from A: ' + path);
      }
    } finally { await context.setOffline(false); await probe.close(); }
    assert.equal(await width.inputValue(), '31');
    assert(await page.evaluate(() => navigator.serviceWorker.controller === window.__previewWitnessController && window.__previewWitnessChanges === 0));
    server.clearFault('B', font);
    let recovery = 'not-exposed';
    if (adapter.retryB) {
      const result = await adapter.retryB({ page, context, server, stage: stages.B });
      assert.equal(result.outcome, 'complete');
      await verifyCache(page, result.cacheName, b);
      const next = await context.newPage();
      try {
        await next.goto(server.origin + '/poc/?locale=de', { waitUntil: 'load' });
        assert.equal(await next.locator('meta[name="semio-trial-identity"]').getAttribute('content'), stages.B.identity);
      } finally { await next.close(); }
      recovery = 'verified';
    }
    return { font, failed, recovery, hits: server.hits() };
  } finally { server.clearFault('B', font); }
}
