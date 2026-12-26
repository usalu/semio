import { readdir, readFile } from 'node:fs/promises';
import { dirname, join, resolve } from 'node:path';
import { readRustSourceClosureV1, rustSourceCountsV1 } from '../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts';
import TOML from '@iarna/toml';

const root = process.cwd();
const cfg = ['target_arch=wasm32', 'target_os=wasi', 'target_family=wasm', 'target_env=p2', 'target_endian=little', 'target_pointer_width=32', 'target_has_atomic=32', 'target_has_atomic=64', 'target_has_atomic=ptr', 'panic=abort'];
const read = path => readFile(path).catch(error => { if (error.code === 'ENOENT') return null; throw error; });
async function walk(dir) {
  const out = [];
  for (const entry of await readdir(dir, { withFileTypes: true })) {
    const path = join(dir, entry.name);
    if (entry.isDirectory() && !['target', 'node_modules', '🗑️generated'].includes(entry.name)) out.push(...await walk(path));
    else if (entry.name === 'Cargo.toml') out.push(path);
  }
  return out;
}
for (const area of process.argv.slice(2)) for (const manifest of await walk(resolve(area))) {
  const model = TOML.parse(await readFile(manifest, 'utf8'));
  if (!model.package || !model.lib?.path) continue;
  const name = model.package.name, entry = resolve(dirname(manifest), model.lib.path);
  try {
    const inputs = await readRustSourceClosureV1([entry], root, cfg, read, { manifestDirectory: dirname(manifest), generated() {}, compilerGenerated() {} });
    const counts = rustSourceCountsV1(inputs);
    if (counts.files > 32 || counts.bytes > 262144 || counts.lines > 4000 || counts.files > 28 || counts.bytes > 235929 || counts.lines > 3600) console.log(JSON.stringify({name, entry, ...counts}));
  } catch (error) { console.log(JSON.stringify({name, error: String(error)})); }
}
