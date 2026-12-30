import {expect, test} from 'bun:test';
import {Database} from 'bun:sqlite';
import {readFile} from 'node:fs/promises';
import {dirname, join, resolve} from 'node:path';
import {limitsCfgSetsV1, limitsReadCrateV1} from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts';
import {readRustSourceClosureV1, rustSourceCountsV1} from '../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🟦️.ts';
import {effectiveCargoSourceBoundaryV1} from '../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts';
import caching from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json';
const contract = {directory: '', owners: [{"directory":"✏️s/🔌️plugins/🧱️block/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor","package":"semio-s-artifact-block-2d-editor"},{"directory":"✏️s/🔌️plugins/🧱️block/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor","package":"semio-s-artifact-block-5d-editor"},{"directory":"✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands","package":"semio-s-artifact-block-3d-editor-commands"}] };

test('Measure Block owners against resolved WASI source budgets', async () => {
  using db = new Database(':memory:');
  const bound = db.query('SELECT ?1 <= ?2 AND ?3 <= ?4 AND ?5 <= ?6 AS admitted');
  const measured = [];
  for (const owner of contract.owners) {
    const manifest = join(contract.directory, owner.directory, '📦️packages/🦀️rust/Cargo.toml');
    const crate = limitsReadCrateV1(process.cwd(), manifest);
    if (!crate) {
      measured.push({owner: owner.package, admitted: null});
      continue;
    }
    expect(crate.name).toBe(owner.package);
    const library = crate.entries.find(entry => entry.kind === 'lib')!;
    const cfg = limitsCfgSetsV1(crate.features).find(set => set.name === 'wasm32')!.cfg;
    const inputs = await readRustSourceClosureV1([library.path], process.cwd(), cfg, async source => {
      try {
        return await readFile(source);
      } catch (error) {
        if ((error as NodeJS.ErrnoException).code === 'ENOENT') return null;
        throw error;
      }
    }, {manifestDirectory: resolve(dirname(manifest)), generated: () => undefined, compilerGenerated: () => undefined});
    const {files, bytes, lines} = rustSourceCountsV1(inputs);
    const {maxSourceFiles, maxSourceBytes, maxActiveLines} = effectiveCargoSourceBoundaryV1(caching.storage.sourceBoundary, crate.ownBoundary, {manifest, packageName: crate.name, target: library.target, kind: library.unitKind});
    const admitted = bound.get(files, maxSourceFiles, bytes, maxSourceBytes, lines, maxActiveLines);
    if (owner.package === "semio-s-artifact-stdio-xlsx-base-model") expect(maxActiveLines).toBe(4608);
    measured.push({owner: owner.package, admitted, files, bytes, lines, maxSourceFiles, maxSourceBytes, maxActiveLines});
  }
  console.info(JSON.stringify(measured));

});
