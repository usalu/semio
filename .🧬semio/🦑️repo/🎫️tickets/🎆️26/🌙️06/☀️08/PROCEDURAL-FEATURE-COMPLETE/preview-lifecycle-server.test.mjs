import { test, expect } from 'bun:test';
import { request } from '@playwright/test';
import { mkdtemp, mkdir, writeFile, readFile, rm } from 'node:fs/promises';
import { createHash } from 'node:crypto';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import fixture from './preview-lifecycle-server-fixture.json';
import { startPreviewLifecycleServerV1 } from './preview-lifecycle-server.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const hash = bytes => createHash('sha256').update(bytes).digest('hex');

test('isolated stages, precise faults, immutable files, and truthful receipts', async () => {
  const generated = join(here, '🗑️generated');
  await mkdir(generated, { recursive: true });
  const base = await mkdtemp(join(generated, 'lifecycle-server-'));
  let server, client;
  try {
    for (const dir of ['root', 'A', 'B']) await mkdir(join(base, dir));
    await writeFile(join(base, 'root', 'index.html'), fixture.root);
    for (const build of ['A', 'B']) {
      await writeFile(join(base, build, 'index.html'), fixture[build]);
      await writeFile(join(base, build, 'asset.js'), fixture.asset);
    }
    server = await startPreviewLifecycleServerV1({ root: join(base, 'root'), artifacts: { A: join(base, 'A'), B: join(base, 'B') } });
    client = await request.newContext();
    const get = path => client.get(server.origin + path);
    let response = await get('/');
    expect(await response.text()).toBe(fixture.root);
    expect(response.headers()['cache-control']).toBe('no-store');
    expect(await (await get('/poc/')).text()).toBe(fixture.A);
    server.select('B');
    expect(await (await get('/poc/?v=2')).text()).toBe(fixture.B);
    server.setFault({ build: 'B', path: '/poc/asset.js', kind: 'status', status: fixture.failureStatus });
    response = await get('/poc/asset.js');
    expect(response.status()).toBe(fixture.failureStatus);
    server.select('A');
    expect(await (await get('/poc/asset.js')).text()).toBe(fixture.asset);
    server.select('B');
    server.setFault({ build: 'B', path: '/poc/asset.js', kind: 'corrupt' });
    response = await get('/poc/asset.js');
    const corrupted = await response.body();
    expect(corrupted.equals(Buffer.from(fixture.asset))).toBe(false);
    expect(await readFile(join(base, 'B', 'asset.js'), 'utf8')).toBe(fixture.asset);
    expect(await (await get('/')).text()).toBe(fixture.root);
    const hits = server.hits();
    expect(hits.map(x => [x.ordinal, x.path, x.build, x.status])).toEqual([
      [1, '/', null, 200], [2, '/poc/', 'A', 200], [3, '/poc/', 'B', 200],
      [4, '/poc/asset.js', 'B', fixture.failureStatus], [5, '/poc/asset.js', 'A', 200],
      [6, '/poc/asset.js', 'B', 200], [7, '/', null, 200],
    ]);
    expect(hits[5].sha256).toBe(hash(corrupted));
    expect(hits[5].originalSha256).toBe(hash(Buffer.from(fixture.asset)));
    expect(hits[5].bytes).toBe(corrupted.length);
    server.clearFault('B', '/poc/asset.js');
    expect(await (await get('/poc/asset.js')).text()).toBe(fixture.asset);
  } finally {
    if (client) await client.dispose();
    if (server) await server.close();
    await rm(base, { recursive: true, force: true });
  }
});

test('delay exposes the started hit and releases the exact selected response', async () => {
  const generated = join(here, '🗑️generated');
  await mkdir(generated, { recursive: true });
  const base = await mkdtemp(join(generated, 'lifecycle-delay-'));
  let server, client;
  try {
    for (const dir of ['root', 'A', 'B']) { await mkdir(join(base, dir)); await writeFile(join(base, dir, 'index.html'), fixture[dir] ?? fixture.root); }
    server = await startPreviewLifecycleServerV1({ root: join(base, 'root'), artifacts: { A: join(base, 'A'), B: join(base, 'B') } });
    client = await request.newContext();
    server.select('B');
    server.setFault({build: 'B', path: '/poc/', kind: 'delay', timeoutMs: 2000});
    const response = client.get(server.origin + '/poc/');
    for (let i = 0; i < 100 && !server.hits().length; i++) await new Promise(resolve => setTimeout(resolve, 10));
    expect(server.hits()[0]).toMatchObject({path: '/poc/', build: 'B', status: null, fault: 'delay'});
    server.select('A');
    server.releaseDelayed();
    expect(await (await response).text()).toBe(fixture.B);
    expect(server.hits()[0].status).toBe(200);
    expect(() => server.setFault({build: 'B', path: '/poc/', kind: 'delay', timeoutMs: 30001})).toThrow();
  } finally {
    if (server) server.releaseDelayed();
    if (client) await client.dispose();
    if (server) await server.close();
    await rm(base, {recursive: true, force: true});
  }
});
