import { mkdtemp, mkdir, rm, writeFile } from 'node:fs/promises';
import { resolve, join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { sha256 } from '@noble/hashes/sha2.js';
import { bytesToHex } from '@noble/hashes/utils.js';
import assert from 'node:assert/strict';
const root = process.cwd();
const { CurrentPhysicalOwnerV1, mapBoundedV1 } = await import(pathToFileURL(resolve(root, '🧰️framework/🔨️modules/📁️filesystem/🧾️observation/📁️current/🟦️.ts')).href);
const base = resolve(root, '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️24/GET-DWG-ARTIFACT-EDITOR-PRODUCTION-READY/🗑️generated');
await mkdir(base, { recursive: true });
const dir = await mkdtemp(join(base, 'provenance-fixture-'));
try {
  const paths = [], expected = [];
  for (let i = 0; i < 32; i++) {
    const bytes = Uint8Array.from({ length: 16384 }, (_, j) => (i * 13 + j * 7) & 255);
    const path = join(dir, `${i}.bin`);
    await writeFile(path, bytes);
    paths.push(path); expected.push(bytesToHex(sha256(bytes)));
  }
  const samples = { 1: [], 4: [] };
  for (const limit of [1, 4, 4, 1, 1, 4]) {
    let progress = 0;
    const owner = new CurrentPhysicalOwnerV1(root, { maxBytes: 64_000_000, maxWork: 1_000_000, chunkBytes: 65536, cancelled: () => false, remainingMs: () => 60000, onProgress: () => { progress++; } });
    const start = performance.now();
    const actual = await mapBoundedV1(paths, limit, p => owner.digest(p));
    samples[limit].push(performance.now() - start);
    assert.deepEqual(actual, expected);
    assert.ok(progress > 0);
  }
  let started = 0, active = 0, peak = 0, finished = 0;
  await assert.rejects(mapBoundedV1([0,1,2,3,4,5], 2, async i => {
    started++; active++; peak = Math.max(peak, active);
    try { if (i === 0) throw Error('refused'); await new Promise(r => setTimeout(r, 10)); }
    finally { active--; finished++; }
  }), /refused/);
  assert.equal(active, 0); assert.equal(finished, started); assert.ok(started <= 2); assert.ok(peak <= 2);
  let cancelled = true;
  assert.throws(() => new CurrentPhysicalOwnerV1(root, { maxBytes: 100, maxWork: 100, chunkBytes: 16, cancelled: () => cancelled, remainingMs: () => 1000, onProgress: () => {} }), /cancelled/);
  console.log(JSON.stringify({ samplesMs: samples, fileCount: paths.length, bytesPerFile: 16384, oracle: '@noble/hashes SHA-256', ordered: true, failureDrains: true, cancellation: 'before admission' }));
} finally { await rm(dir, { recursive: true, force: true }); }
