import { readFile, readdir, writeFile } from 'node:fs/promises';
import { createReadStream } from 'node:fs';
import { createHash } from 'node:crypto';
import { basename, dirname, join, relative, resolve, sep } from 'node:path';
const packages: Record<string, string> = {
  'process': 'semio-hub-process-component',
  'process-extension-concrete': 'semio-s-plugin-process-concrete-component',
  'process-extension-metal': 'semio-s-plugin-process-metal-component',
  'process-extension-robotic': 'semio-s-plugin-process-robotic-component',
  'process-extension-wood': 'semio-s-plugin-process-wood-component',
};
const sha = /^[a-f0-9]{64}$/;
export function validateRunMap(value: unknown): Record<string, string> {
  if (!value || typeof value !== 'object' || Array.isArray(value)) throw Error('run map must be an object');
  const map = value as Record<string, unknown>, ids = Object.keys(packages);
  if (Object.keys(map).length !== ids.length || ids.some(id => typeof map[id] !== 'string' || !/^w[A-Za-z0-9]{6}$/.test(map[id] as string))) throw Error('run map must identify the five managed warm runs');
  return map as Record<string, string>;
}
const within = (base: string, file: string) => { const r = relative(base, file); return r !== '' && r !== '..' && !r.startsWith('..' + sep) && !r.startsWith(sep); };
async function digest(file: string) { const hash = createHash('sha256'); for await (const chunk of createReadStream(file)) hash.update(chunk); return hash.digest('hex'); }
export async function deriveRun({ runsRoot, sourceRoot, sourceDigest, id, run }: { runsRoot: string; sourceRoot: string; sourceDigest: string; id: string; run: string }): Promise<string> {
  if (!packages[id] || !/^w[A-Za-z0-9]{6}$/.test(run) || !sha.test(sourceDigest)) throw Error('invalid run selection');
  const source = resolve(sourceRoot), runs = resolve(runsRoot), runRoot = join(runs, run);
  if (basename(dirname(source)) !== 'c' || !sourceDigest.startsWith(basename(source))) throw Error('managed source cut required');
  const snapshot = JSON.parse(await readFile(join(source, '.snapshot.json'), 'utf8'));
  if (snapshot.version !== 1 || snapshot.digest !== sourceDigest) throw Error('source-cut receipt mismatch');
  const dir = join(runRoot, 'r/provenance');
  const receipts = (await readdir(dir)).filter(name => /^cargo-unit-provenance-.*\.json$/.test(name));
  let results: string[] = [];
  for (const name of receipts) {
    const receipt = JSON.parse(await readFile(join(dir, name), 'utf8'));
    if (receipt.schema !== 'semio.cargo.provenance-receipt/v1' || receipt.status !== 0 || receipt.cancelled !== false || receipt.cwd !== source || !Array.isArray(receipt.args) || !Array.isArray(receipt.units) || !Array.isArray(receipt.strings)) continue;
    const args = receipt.args, pkg = packages[id];
    if (!args.some((x: string, i: number) => x === '-p' && args[i+1] === pkg) || !args.some((x: string, i: number) => x === '--profile' && args[i+1] === 'prototype') || !args.some((x: string, i: number) => x === '--target' && args[i+1] === 'wasm32-wasip2')) continue;
    for (const unit of receipt.units) {
      const message = unit.message;
      if (!message?.target?.kind?.includes('cdylib') || !message.package_id?.includes('#' + pkg + '@') || typeof message.manifest_path !== 'string' || !within(source, message.manifest_path)) continue;
      for (const artifact of unit.artifacts ?? []) {
        const staged = receipt.strings[artifact.stagedPath], output = receipt.strings[artifact.path];
        if (typeof staged !== 'string' || !within(join(runRoot, 'w'), staged) || basename(staged) !== 'component.wasm' || !Array.isArray(message.filenames) || !message.filenames.includes(output) || !sha.test(artifact.sha256) || artifact.sha256 !== artifact.stagedSha256) continue;
        const metadata = JSON.parse(await readFile(join(dirname(staged), '.semio-artifact.json'), 'utf8'));
        if (metadata.version !== 1 || metadata.owner !== relative(source, message.manifest_path).split(sep).join('/') || !Array.isArray(metadata.files) || !metadata.files.includes('component.wasm')) throw Error('staged component ownership mismatch');
        if (await digest(staged) !== artifact.stagedSha256) throw Error('staged component digest mismatch');
        results.push(artifact.stagedSha256);
      }
    }
  }
  if (results.length !== 1) throw Error('expected exactly one successful staged producer for ' + id);
  return results[0]!;
}
if (import.meta.main) {
  const [runsRoot, sourceRoot, sourceDigest, mapFile, output, ...extra] = process.argv.slice(2);
  if (!runsRoot || !sourceRoot || !sourceDigest || !mapFile || !output || extra.length) throw Error('usage: repo <script> <managed components/runs> <captured source root> <full source digest> <run-map.json> <output-hashes.json>');
  const selection = validateRunMap(JSON.parse(await readFile(mapFile, 'utf8'))), result: Record<string, string> = {};
  for (const [id, run] of Object.entries(selection)) result[id] = await deriveRun({runsRoot, sourceRoot, sourceDigest, id, run});
  await writeFile(output, JSON.stringify(result, null, 2) + '\n', {flag:'wx'});
  console.log('Derived five staged component hashes: ' + output);
}
