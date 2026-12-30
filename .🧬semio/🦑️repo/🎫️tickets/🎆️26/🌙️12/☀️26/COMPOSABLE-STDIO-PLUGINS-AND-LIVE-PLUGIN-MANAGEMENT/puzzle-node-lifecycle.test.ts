import {limitsCfgSetsV1, limitsReadCrateV1} from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts';
import {readRustSourceClosureV1, rustSourceCountsV1} from '../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🟦️.ts';
import {effectiveCargoSourceBoundaryV1} from '../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts';
import caching from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json';
import workspace from './puzzle-2d-workspace.cases.json';
import {dirname, resolve} from 'node:path';
import {test, expect} from 'bun:test';
import {Database} from 'bun:sqlite';
import {readFile} from 'node:fs/promises';

const ownerNames = ['semio-s-artifact-puzzle-2d-mutation-core', 'semio-s-artifact-puzzle-2d-node-preparation'];
const owners = ownerNames.map(name => {
 const owner = workspace.owners.find(entry => entry.name === name);
 if (!owner) throw Error('Missing fixture owner ' + name);
 return owner;
});
const aggregate = '✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🧪️tests/🧬️retained-clone/📦️packages/🦀️rust/Cargo.toml';

for (const {name, manifest} of [...owners, {name: 'semio-s-artifact-puzzle-2d-mutations', manifest: aggregate}]) {
 test(name + ' fits its effective WASI source boundary', async () => {
  const crate = limitsReadCrateV1(process.cwd(), manifest)!;
  expect(crate.name).toBe(name);
  const lib = crate.entries.find(entry => entry.kind === 'lib')!;
  const cfg = limitsCfgSetsV1(crate.features).find(set => set.name === 'wasm32')!.cfg;
  const inputs = await readRustSourceClosureV1([lib.path], process.cwd(), cfg, async source => {
   try {
    return await readFile(source);
   } catch (error) {
    if ((error as NodeJS.ErrnoException).code === 'ENOENT') return null;
    throw error;
   }
  }, {manifestDirectory: resolve(dirname(manifest)), generated: () => undefined, compilerGenerated: () => undefined});
  const {files, bytes, lines} = rustSourceCountsV1(inputs);
  const limits = effectiveCargoSourceBoundaryV1(caching.storage.sourceBoundary, crate.ownBoundary, {manifest, packageName: name, target: lib.target, kind: lib.unitKind});
  using db = new Database(':memory:');
  expect(db.query('SELECT ?1 > 0 AND ?1 <= ?2 AND ?3 <= ?4 AND ?5 <= ?6 AS admitted').get(files, limits.maxSourceFiles, bytes, limits.maxSourceBytes, lines, limits.maxActiveLines)).toEqual({admitted: 1});
 });
}
