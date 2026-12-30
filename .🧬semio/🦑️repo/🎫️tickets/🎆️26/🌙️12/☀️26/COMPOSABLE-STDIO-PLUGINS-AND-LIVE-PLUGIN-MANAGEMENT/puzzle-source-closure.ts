import fs from 'node:fs/promises';
import {dirname, join, relative, resolve} from 'node:path';
import {limitsReadCrateV1, limitsCfgSetsV1} from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts';
import {readRustSourceClosureV1, rustSourceCountsV1} from '../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🟦️.ts';

const root = process.cwd();
const paths = process.argv.slice(2);
if (!paths.length) throw Error('Specify source directories to measure');
async function findManifests(directory: string): Promise<string[]> {
  const entries = await fs.readdir(directory, {withFileTypes: true});
  const found: string[] = [];
  for (const entry of entries) {
    const path = join(directory, entry.name);
    if (entry.isFile() && entry.name === 'Cargo.toml') found.push(path);
    if (entry.isDirectory() && !entry.name.startsWith('.') && !['target', 'node_modules'].includes(entry.name)) {
      found.push(...await findManifests(path));
    }
  }
  return found;
}
const manifests = (await Promise.all(paths.map(path => findManifests(path)))).flat().sort();
let scanned = 0;
let refused = 0;
for (const manifest of manifests) {
  const crate = limitsReadCrateV1(root, manifest);
  if (!crate) continue;
  const cfg = limitsCfgSetsV1(crate.features).find(set => set.name === 'wasm32')!.cfg;
  for (const entry of crate.entries.filter(entry => entry.kind === 'lib')) {
    try {
      const inputs = await readRustSourceClosureV1([entry.path], root, cfg, async path => {
        try {
          return await fs.readFile(path);
        } catch (error) {
          if ((error as NodeJS.ErrnoException).code === 'ENOENT') return null;
          throw error;
        }
      }, {manifestDirectory: resolve(dirname(manifest)), generated: () => undefined, compilerGenerated: () => undefined});
      console.log(JSON.stringify(inputs));
      const {files, bytes, lines} = rustSourceCountsV1(inputs);
      const maximums = crate.boundary;
      const pressure = Math.max(files / maximums.maxSourceFiles, bytes / maximums.maxSourceBytes, lines / maximums.maxActiveLines);
      if (pressure >= 0.96) console.log(JSON.stringify({name: crate.name, manifest, pressure, files, bytes, lines, limits: maximums}));
      scanned++;
      if (scanned % 100 === 0) console.log(JSON.stringify({scanned, manifests: manifests.length, refused}));
    } catch (error) {
      refused++;
      console.log(JSON.stringify({name: crate.name, manifest, refused: String(error).slice(0, 320)}));
    }
  }
}
console.log(JSON.stringify({scanned, manifests: manifests.length, refused, scope: paths.map(path => relative(root, path))}));
