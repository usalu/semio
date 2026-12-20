import { createHash } from 'node:crypto';
import { existsSync, lstatSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { currentProof } from './renderer-source-proof';

type Delivery = { id: string; root: string; files: readonly string[]; request: { owner: string } };
const bases: Record<string, string> = { surface: 'framework_surface', editor: 'framework_editor', graph: 'framework_os_node_graph' };
const digest = (data: Buffer) => createHash('sha256').update(data).digest('hex');
/** 📦 Validates every renderer before publishing into exclusively created destinations. */
export function publishRenderer(deliveries: readonly Delivery[], generated: string, verifySource: (base: string) => string): string[] {
  const prepared = deliveries.map(d => {
    const base = bases[d.id];
    if (!base || new Set(d.files).size !== 4 || d.files.some(f => ![`${base}.js`, `${base}_bg.wasm`, `${base}.d.ts`, `${base}_bg.wasm.d.ts`].includes(f))) throw Error(`Unexpected files for ${d.id}`);
    const proof = readFileSync(join(generated, `${base}.sha256`), 'utf8').trim();
    if (!/^[a-f0-9]{64}$/.test(proof) || readFileSync(join(generated, `${base}.before.sha256`), 'utf8').trim() !== proof || readFileSync(join(generated, `${base}.after.sha256`), 'utf8').trim() !== proof || verifySource(base) !== proof) throw Error(`Source proof mismatch for ${base}`);
    const lines = readFileSync(join(generated, `${base}.outputs.sha256`), 'utf8').trim().split('\n');
    const hashes = new Map(lines.map(line => { const m = /^([a-f0-9]{64})  (.+)$/.exec(line); if (!m) throw Error('Invalid output hash'); return [m[2]!, m[1]!] as const; }));
    if (lines.length !== 4 || hashes.size !== 4) throw Error(`Invalid hash inventory for ${base}`);
    const files = new Map(d.files.map(f => { const path = join(generated, `out-${base}`, f); if (!lstatSync(path).isFile()) throw Error(`Not a regular file: ${path}`); const bytes = readFileSync(path); if (!bytes.length || digest(bytes) !== hashes.get(f)) throw Error(`Hash mismatch: ${path}`); return [f, bytes] as const; }));
    const manifest = JSON.stringify({ version: 1, owner: d.request.owner, files: [...d.files].sort() });
    if (existsSync(d.root)) {
      if (!lstatSync(d.root).isDirectory()) throw Error(`Publication conflict: ${d.root}`);
      const existing = readdirSync(d.root).sort(), expected = [...d.files, '.semio-artifact.json'].sort();
      if (JSON.stringify(existing) !== JSON.stringify(expected)) throw Error(`Publication conflict: ${d.root}`);
      const m = JSON.parse(readFileSync(join(d.root, '.semio-artifact.json'), 'utf8'));
      if (m.version !== 1 || m.owner !== d.request.owner || JSON.stringify(m.files) !== JSON.stringify([...d.files].sort())) throw Error(`Publication conflict: ${d.root}`);
      for (const [name, bytes] of files) if (!lstatSync(join(d.root, name)).isFile() || !readFileSync(join(d.root, name)).equals(bytes)) throw Error(`Publication conflict: ${d.root}/${name}`);
      return { d, files, manifest, existing: true };
    }
    return { d, files, manifest, existing: false };
  });
  for (const item of prepared) {
    if (item.existing) continue;
    mkdirSync(dirname(item.d.root), { recursive: true });
    mkdirSync(item.d.root);
    for (const [name, bytes] of item.files) writeFileSync(join(item.d.root, name), bytes, { flag: 'wx' });
    writeFileSync(join(item.d.root, '.semio-artifact.json'), item.manifest, { flag: 'wx' });
  }
  return prepared.map(x => `${x.d.id}: ${x.existing ? 'unchanged' : 'published'}`);
}
if (import.meta.main) {
  const root = resolve(import.meta.dir, '../../../../../../..');
  const { frameworkOsEngineDeliveriesV1 } = await import(join(root, '🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/🟦️.ts'));
  console.log(publishRenderer(frameworkOsEngineDeliveriesV1(join(root, '.cache/b/p/m'), { version: 1, mode: 'prototype', facet: 'renderer' }), join(import.meta.dir, '🗑️generated/renderer'), base => currentProof(root, base)).join('\n'));
}
