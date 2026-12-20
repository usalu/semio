import { strict as assert } from 'node:assert';
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { publishRenderer } from './renderer-publisher';
const dir = join(import.meta.dir, '🗑️generated/renderer-publisher-test');
rmSync(dir, { recursive: true, force: true }); mkdirSync(dir, { recursive: true });
try {
  const generated = join(dir, 'input'), proof = 'a'.repeat(64), ids = [['surface', 'framework_surface'], ['editor', 'framework_editor'], ['graph', 'framework_os_node_graph']];
  mkdirSync(generated); writeFileSync(join(generated, 'source-before.sha256'), proof);
  const deliveries = ids.map(([id, base]) => {
    const files = [`${base}.js`, `${base}_bg.wasm`, `${base}.d.ts`, `${base}_bg.wasm.d.ts`], out = join(generated, `out-${base}`);
    mkdirSync(out); for (const suffix of ['sha256', 'before.sha256', 'after.sha256']) writeFileSync(join(generated, `${base}.${suffix}`), proof);
    const hashes = files.map(f => { const data = Buffer.from(`sample ${f}`); writeFileSync(join(out, f), data); return `${createHash('sha256').update(data).digest('hex')}  ${f}`; });
    writeFileSync(join(generated, `${base}.outputs.sha256`), hashes.join('\n') + '\n');
    return { id: id!, root: join(dir, 'products', id!), files, request: { owner: id! } };
  });
  const broken = join(generated, 'out-framework_os_node_graph', 'framework_os_node_graph.js');
  const original = readFileSync(broken); writeFileSync(broken, 'tampered');
  assert.throws(() => publishRenderer(deliveries, generated, () => proof), /Hash mismatch/); assert.equal(existsSync(join(dir, 'products')), false);
  writeFileSync(broken, original);
  assert.throws(() => publishRenderer(deliveries, generated, () => 'c'.repeat(64)), /Source proof mismatch/); assert.equal(existsSync(join(dir, 'products')), false);
  const graphProof = join(generated, 'framework_os_node_graph.sha256'); writeFileSync(graphProof, 'b'.repeat(64));
  assert.throws(() => publishRenderer(deliveries, generated, () => proof), /Source proof mismatch/); assert.equal(existsSync(join(dir, 'products')), false); writeFileSync(graphProof, proof);
  const graphHashes = join(generated, 'framework_os_node_graph.outputs.sha256'), hashes = readFileSync(graphHashes); writeFileSync(graphHashes, 'invalid\n');
  assert.throws(() => publishRenderer(deliveries, generated, () => proof), /Invalid output hash/); assert.equal(existsSync(join(dir, 'products')), false); writeFileSync(graphHashes, hashes);
  mkdirSync(deliveries[2]!.root, { recursive: true }); writeFileSync(join(deliveries[2]!.root, 'foreign'), 'keep');
  assert.throws(() => publishRenderer(deliveries, generated, () => proof), /Publication conflict/); assert.equal(existsSync(deliveries[0]!.root), false);
  rmSync(deliveries[2]!.root, { recursive: true });
  assert.deepEqual(publishRenderer(deliveries, generated, () => proof), ['surface: published', 'editor: published', 'graph: published']);
  assert.deepEqual(publishRenderer(deliveries, generated, () => proof), ['surface: unchanged', 'editor: unchanged', 'graph: unchanged']);
  const existing = join(deliveries[2]!.root, deliveries[2]!.files[0]!); writeFileSync(existing, 'preserve');
  assert.throws(() => publishRenderer(deliveries, generated, () => proof), /Publication conflict/); assert.equal(readFileSync(existing, 'utf8'), 'preserve');
  console.log('renderer publisher: hash rejection, publication, no-op and conflict preservation passed');
} finally { rmSync(dir, { recursive: true, force: true }); }
