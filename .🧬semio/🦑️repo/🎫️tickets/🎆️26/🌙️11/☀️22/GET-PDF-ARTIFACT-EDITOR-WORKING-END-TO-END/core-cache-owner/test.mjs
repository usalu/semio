import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
import { createShardCoreWriteOwner, compileShardCoreDetached, defaultCompile } from './candidate.mjs';

const require = createRequire(import.meta.url);
const ts = require(process.cwd() + '/node_modules/typescript/lib/typescript.js');
const currentPath = process.cwd() + '/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🔌️actor-loading-and-replies/🧊️core-cache/🟦️.ts';
const source = await readFile(currentPath, 'utf8');
const js = ts.transpileModule(source, { compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS } }).outputText;
const exported = {};
const currentCompile = async response => { for await (const _chunk of response.body) {} return 'compiled'; };
new Function('exports', 'WebAssembly', 'DecompressionStream', 'Response', js)(exported, { compileStreaming: currentCompile }, globalThis.DecompressionStream, Response);
const current = exported.compileShardCore;
const origin = 'https://example.test';
const url = origin + '/a.wasm?h=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa';
const deferred = () => { let resolve; const promise = new Promise(done => { resolve = done; }); return { promise, resolve }; };
const flush = () => new Promise(resolve => setImmediate(resolve));
function response(size, declared = size, header = '', chunkSize = 65536) {
  let left = size;
  const body = new ReadableStream({ pull(controller) { if (!left) { controller.close(); return; } const length = Math.min(left, chunkSize); left -= length; controller.enqueue(new Uint8Array(length)); } });
  const headers = {};
  if (declared !== null) headers['content-length'] = String(declared);
  if (header) headers['cache-control'] = header;
  return new Response(body, { headers });
}
class FakeCache {
  constructor({ putGate, keysGate, failPut = false } = {}) { this.putGate = putGate; this.keysGate = keysGate; this.failPut = failPut; this.putStarted = deferred(); this.keysStarted = deferred(); this.map = new Map(); this.events = []; }
  async match(key) { this.events.push('match'); const bytes = this.map.get(key); return bytes === undefined ? undefined : response(bytes, bytes); }
  async put(key, value) { this.events.push('put'); this.putStarted.resolve(); if (this.putGate) await this.putGate.promise; if (this.failPut) throw Error('put failed'); let count = 0; for await (const chunk of value.body) count += chunk.byteLength; this.map.set(key, count); }
  async keys() { this.events.push('keys'); this.keysStarted.resolve(); if (this.keysGate) await this.keysGate.promise; return [...this.map.keys()].map(url => ({ url })); }
  async delete(key) { this.events.push('delete'); return this.map.delete(typeof key === 'string' ? key : key.url); }
}
const compiler = async r => { for await (const _chunk of r.body) {} return 'compiled'; };
const scheduleTasks = () => { const tasks = []; return { tasks, schedule: task => tasks.push(task), async run() { while (tasks.length) await tasks.shift()(); } }; };

{
  const putGate = deferred(), keysGate = deferred(), cache = new FakeCache({ putGate, keysGate });
  let ready = false;
  const result = current(url, origin, async () => response(4), async () => cache).then(value => { ready = true; return value; });
  await cache.putStarted.promise;
  await flush();
  assert.equal(ready, false, 'current waits for put');
  putGate.resolve();
  await cache.keysStarted.promise;
  await flush();
  assert.equal(ready, false, 'current waits for keys');
  keysGate.resolve();
  assert.equal(await result, 'compiled');
}
{
  const putGate = deferred(), keysGate = deferred(), cache = new FakeCache({ putGate, keysGate }), scheduler = scheduleTasks();
  const owner = createShardCoreWriteOwner({ schedule: scheduler.schedule });
  const result = await compileShardCoreDetached(url, origin, owner, async () => response(4), async () => cache, compiler);
  assert.equal(result, 'compiled');
  assert.deepEqual(cache.events, ['match'], 'ready before persistence starts');
  assert.equal(owner.snapshot().bytes, 4);
  const task = scheduler.tasks.shift()();
  await cache.putStarted.promise;
  putGate.resolve();
  await cache.keysStarted.promise;
  keysGate.resolve();
  await task;
  await owner.idle();
  assert.equal(owner.snapshot().entries, 0);
  assert.equal(cache.map.get(url), 4);
}
{
  const cases = JSON.parse(await readFile(fileURLToPath(new URL('./cases.json', import.meta.url)), 'utf8'));
  for (const test of cases) {
    const cache = new FakeCache(), scheduler = scheduleTasks(), owner = createShardCoreWriteOwner({ schedule: scheduler.schedule });
    const value = await compileShardCoreDetached(test.url, origin, owner, async () => response(test.actual, test.declared, test.header), async () => cache, compiler);
    assert.equal(value, 'compiled', test.name);
    await scheduler.run();
    await owner.idle();
    assert.equal(cache.map.has(test.url), test.stored, test.name);
    assert.equal(owner.snapshot().bytes, 0, test.name);
  }
}
{
  const scheduler = scheduleTasks(), cache = new FakeCache(), owner = createShardCoreWriteOwner({ schedule: scheduler.schedule });
  await assert.rejects(compileShardCoreDetached(url, origin, owner, async () => response(4), async () => cache, async r => { for await (const _chunk of r.body) {} throw Error('compile failed'); }), /compile failed/);
  assert.equal(owner.snapshot().entries, 0);
  assert.equal(scheduler.tasks.length, 0);
  const bad = new FakeCache({ failPut: true });
  assert.equal(await compileShardCoreDetached(url, origin, owner, async () => response(4), async () => bad, compiler), 'compiled');
  await scheduler.run();
  await owner.idle();
  assert.deepEqual(owner.snapshot(), { bytes: 0, entries: 0, queued: 0, running: false, scheduled: false });
}
{
  const scheduler = scheduleTasks(), cache = new FakeCache(), owner = createShardCoreWriteOwner({ schedule: scheduler.schedule });
  const other = origin + '/b.wasm?h=bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb';
  await Promise.all([
    compileShardCoreDetached(url, origin, owner, async () => response(30 * 1024 * 1024), async () => cache, compiler),
    compileShardCoreDetached(other, origin, owner, async () => response(2 * 1024 * 1024), async () => cache, compiler),
  ]);
  assert.equal(owner.snapshot().bytes, 32 * 1024 * 1024);
  assert.equal(owner.snapshot().entries, 2);
  await scheduler.run();
  await owner.idle();
  assert.equal(cache.map.get(url), 30 * 1024 * 1024);
  assert.equal(cache.map.get(other), 2 * 1024 * 1024);
}
{
  const scheduler = scheduleTasks(), cache = new FakeCache(), owner = createShardCoreWriteOwner({ maxBytes: 6, maxEntryBytes: 6, maxEntries: 2, schedule: scheduler.schedule });
  const other = origin + '/b.wasm?h=bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb';
  await Promise.all([url, other].map(key => compileShardCoreDetached(key, origin, owner, async () => response(4), async () => cache, compiler)));
  assert.equal(owner.snapshot().entries, 1, 'actual bytes enforce total cap');
  assert.equal(owner.snapshot().bytes, 4);
  await scheduler.run();
  await owner.idle();
}
{
  const scheduler = scheduleTasks(), cache = new FakeCache(), owner = createShardCoreWriteOwner({ schedule: scheduler.schedule });
  const abort = new AbortController();
  await compileShardCoreDetached(url, origin, owner, async () => response(4), async () => cache, compiler, abort.signal);
  abort.abort();
  await scheduler.run();
  await owner.idle();
  assert.equal(cache.map.size, 0, 'canceled queued task must not persist');
  assert.equal(owner.snapshot().entries, 0);
}
{
  const serialized = new Function('return (() => { const defaultCompile = ' + defaultCompile.toString() + '; const createShardCoreWriteOwner = ' + createShardCoreWriteOwner.toString() + '; const compileShardCoreDetached = ' + compileShardCoreDetached.toString() + '; return { createShardCoreWriteOwner, compileShardCoreDetached }; })()')();
  const scheduler = scheduleTasks(), cache = new FakeCache(), owner = serialized.createShardCoreWriteOwner({ schedule: scheduler.schedule });
  assert.equal(await serialized.compileShardCoreDetached(url, origin, owner, async () => response(4), async () => cache, compiler), 'compiled');
  await scheduler.run();
  await owner.idle();
  assert.equal(cache.map.get(url), 4);
}

{
  const scheduler = scheduleTasks(), cache = new FakeCache(), owner = createShardCoreWriteOwner({ maxChunks: 2, schedule: scheduler.schedule });
  const originalClone = Response.prototype.clone;
  Response.prototype.clone = () => { throw Error('clone forbidden'); };
  try { assert.equal(await compileShardCoreDetached(url, origin, owner, async () => response(4, 4, '', 1), async () => cache, compiler), 'compiled'); }
  finally { Response.prototype.clone = originalClone; }
  assert.equal(owner.snapshot().entries, 0, 'too many chunks abandon capture');
  assert.equal(scheduler.tasks.length, 0);
}
{
  const cache = new FakeCache(), owner = createShardCoreWriteOwner({ schedule: () => { throw Error('scheduler failed'); } });
  assert.equal(await compileShardCoreDetached(url, origin, owner, async () => response(4), async () => cache, compiler), 'compiled');
  assert.equal(owner.snapshot().entries, 0);
  await owner.idle();
}
{
  const scheduler = scheduleTasks(), cache = new FakeCache(), owner = createShardCoreWriteOwner({ maxEntries: 2, schedule: scheduler.schedule });
  const urls = ['a', 'b', 'c'].map((name, i) => origin + '/' + name + '.wasm?h=' + String(i).repeat(32));
  await Promise.all(urls.map(key => compileShardCoreDetached(key, origin, owner, async () => response(4), async () => cache, compiler)));
  assert.equal(owner.snapshot().entries, 2, 'entry admission is bounded');
  await scheduler.run();
  assert.equal(cache.map.size, 2);
}
{
  const gate = deferred(), cache = new FakeCache({ putGate: gate }), scheduler = scheduleTasks(), owner = createShardCoreWriteOwner({ schedule: scheduler.schedule });
  const other = origin + '/a.wasm?h=bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb';
  await Promise.all([url, other].map(key => compileShardCoreDetached(key, origin, owner, async () => response(4), async () => cache, compiler)));
  const first = scheduler.tasks.shift()();
  await cache.putStarted.promise;
  assert.equal(cache.events.filter(e => e === 'put').length, 1, 'writes stay serial');
  gate.resolve();
  await first;
  await scheduler.run();
  assert.ok(cache.map.has(url) && cache.map.has(other), 'revision hashes are independent keys');
  await owner.idle();
}


{
  const scheduler = scheduleTasks(), cache = new FakeCache(), owner = createShardCoreWriteOwner({ schedule: scheduler.schedule });
  const abort = new AbortController();
  const during = async r => { let first = true; for await (const _chunk of r.body) { if (first) { abort.abort(); first = false; } } return 'compiled'; };
  assert.equal(await compileShardCoreDetached(url, origin, owner, async () => response(4, 4, '', 1), async () => cache, during, abort.signal), 'compiled');
  assert.equal(owner.snapshot().entries, 0, 'abort while compiling releases capture');
  assert.equal(scheduler.tasks.length, 0);
}
{
  const scheduler = scheduleTasks(), cache = new FakeCache(), owner = createShardCoreWriteOwner({ schedule: scheduler.schedule });
  let requested;
  cache.match = async () => response(4, 4, 'public, no-store');
  await compileShardCoreDetached(url, origin, owner, async (_key, init) => { requested = init.cache; return response(4, 4, 'no-store'); }, async () => cache, compiler);
  assert.equal(requested, 'reload', 'cached no-store response forces reload');
  assert.equal(scheduler.tasks.length, 0);
}
{
  const scheduler = scheduleTasks(), owner = createShardCoreWriteOwner({ schedule: scheduler.schedule });
  assert.equal(await compileShardCoreDetached(url, origin, owner, async () => response(4), async () => { throw Error('cache unavailable'); }, compiler), 'compiled');
  assert.equal(owner.snapshot().entries, 0);
}
{
  const scheduler = scheduleTasks(), cache = new FakeCache(), owner = createShardCoreWriteOwner({ schedule: scheduler.schedule });
  cache.keys = async () => { throw Error('keys unavailable'); };
  await compileShardCoreDetached(url, origin, owner, async () => response(4), async () => cache, compiler);
  await scheduler.run();
  await owner.idle();
  assert.equal(owner.snapshot().entries, 0, 'keys failure releases ownership');
}
{
  const scheduler = scheduleTasks(), cache = new FakeCache(), owner = createShardCoreWriteOwner({ schedule: scheduler.schedule });
  await compileShardCoreDetached(url, origin, owner, async () => response(1, 48 * 1024 * 1024 + 1), async () => cache, compiler);
  assert.equal(owner.snapshot().entries, 0, 'oversize declaration is ineligible');
  assert.equal(scheduler.tasks.length, 0);
}


{
  const scheduler = scheduleTasks(), cache = new FakeCache(), owner = createShardCoreWriteOwner({ schedule: scheduler.schedule });
  for (let i = 0; i < 5; i++) cache.map.set(origin + '/prior-' + i + '.wasm?h=' + String(i).repeat(32), 1);
  await compileShardCoreDetached(url, origin, owner, async () => response(4), async () => cache, compiler);
  await scheduler.run();
  await owner.idle();
  assert.equal(cache.map.size, 4, 'serial cache pruning enforces generic entry limit');
  assert.ok(cache.map.has(url), 'write being pruned remains protected');
  assert.equal(cache.events.filter(item => item === 'delete').length, 2);
}
{
  const scheduler = scheduleTasks(), cache = new FakeCache(), owner = createShardCoreWriteOwner({ schedule: scheduler.schedule });
  cache.match = async () => { throw Error('match unavailable'); };
  assert.equal(await compileShardCoreDetached(url, origin, owner, async () => response(4), async () => cache, compiler), 'compiled');
  await scheduler.run();
  await owner.idle();
  assert.equal(cache.map.get(url), 4);
}


{
  const scheduler = scheduleTasks(), cache = new FakeCache(), owner = createShardCoreWriteOwner({ schedule: scheduler.schedule });
  cache.map.set(url, 4);
  assert.equal(await compileShardCoreDetached(url, origin, owner, async () => { throw Error('unexpected network fetch'); }, async () => cache, compiler), 'compiled');
  assert.equal(scheduler.tasks.length, 0, 'warm cache hit compiles without a write');
}
{
  const scheduler = scheduleTasks(), cache = new FakeCache(), owner = createShardCoreWriteOwner({ schedule: scheduler.schedule });
  cache.map.set(url, 4);
  let attempts = 0, requested;
  const flaky = async r => { for await (const _chunk of r.body) {} if (++attempts === 1) throw Error('corrupt cache'); return 'compiled'; };
  assert.equal(await compileShardCoreDetached(url, origin, owner, async (_key, init) => { requested = init.cache; return response(4); }, async () => cache, flaky), 'compiled');
  assert.equal(requested, 'reload');
  assert.ok(cache.events.includes('delete'));
  await scheduler.run();
  await owner.idle();
  assert.equal(cache.map.get(url), 4);
}

console.log('current put/keys blocked readiness; detached readiness preceded persistence; policy, cancellation, failure, actual-byte budget, 30 MiB + 2 MiB, and serialized owner passed');
