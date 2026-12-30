import {limitsCfgSetsV1, limitsReadCrateV1} from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts';
import {readRustSourceClosureV1, rustSourceCountsV1} from '../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🟦️.ts';
import {effectiveCargoSourceBoundaryV1} from '../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts';
import caching from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json';
import {dirname, resolve} from 'node:path';
import {expect, test} from 'bun:test';
import {Database} from 'bun:sqlite';
import {readFile} from 'node:fs/promises';
import contract from './puzzle-geometry-owner.cases.json';

test('geometry catalog import is owned independently and wired into its consumer', async () => {
  const root = '✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any';
  const owner = await readFile(root + '/✏️editor/🖌️session/📥️snapshot-import/🧬️geometry/📦️packages/🦀️rust/Cargo.toml', 'utf8');
  const consumer = await readFile(root + '/✏️editor/📦️packages/🦀️rust/Cargo.toml', 'utf8');
  using db = new Database(':memory:');
  expect(db.query('SELECT ?1 <> ?2 AS distinct_owners').get(contract.owner, contract.consumer)).toEqual({distinct_owners: 1});
  expect(owner).toContain('name = "' + contract.owner + '"');
  expect(consumer).toContain(contract.owner + ' =');
});

test('geometry owner fits its effective WASI source boundary', async () => {
  const manifest = '✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖌️session/📥️snapshot-import/🧬️geometry/📦️packages/🦀️rust/Cargo.toml';
  const crate = limitsReadCrateV1(process.cwd(), manifest)!;
  expect(crate.name).toBe(contract.owner);
  const lib = crate.entries.find(entry => entry.kind === 'lib')!;
  const cfg = limitsCfgSetsV1(crate.features).find(set => set.name === 'wasm32')!.cfg;
  const inputs = await readRustSourceClosureV1([lib.path], process.cwd(), cfg, async source => { try { return await readFile(source); } catch (error) { if ((error as NodeJS.ErrnoException).code === 'ENOENT') return null; throw error; } }, {manifestDirectory: resolve(dirname(manifest)), generated: () => undefined, compilerGenerated: () => undefined});
  const {files, bytes, lines} = rustSourceCountsV1(inputs);
  const limits = effectiveCargoSourceBoundaryV1(caching.storage.sourceBoundary, crate.ownBoundary, {manifest, packageName: crate.name, target: lib.target, kind: lib.unitKind});
  using db = new Database(':memory:');
  console.info(JSON.stringify({files, bytes, lines, limits}));
  expect(db.query('SELECT ?1 <= ?2 AND ?3 <= ?4 AND ?5 <= ?6 AS admitted').get(files, limits.maxSourceFiles, bytes, limits.maxSourceBytes, lines, limits.maxActiveLines)).toEqual({admitted: 1});
});

test('5D aggregate fits its effective WASI source boundary', async () => {
  const manifest = '✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml';
  const crate = limitsReadCrateV1(process.cwd(), manifest)!;
  expect(crate.name).toBe(contract.consumer);
  const lib = crate.entries.find(entry => entry.kind === 'lib')!;
  const cfg = limitsCfgSetsV1(crate.features).find(set => set.name === 'wasm32')!.cfg;
  const inputs = await readRustSourceClosureV1([lib.path], process.cwd(), cfg, async source => { try { return await readFile(source); } catch (error) { if ((error as NodeJS.ErrnoException).code === 'ENOENT') return null; throw error; } }, {manifestDirectory: resolve(dirname(manifest)), generated: () => undefined, compilerGenerated: () => undefined});
  const {files, bytes, lines} = rustSourceCountsV1(inputs);
  const limits = effectiveCargoSourceBoundaryV1(caching.storage.sourceBoundary, crate.ownBoundary, {manifest, packageName: crate.name, target: lib.target, kind: lib.unitKind});
  using db = new Database(':memory:');
  console.info(JSON.stringify({files, bytes, lines, limits}));
  expect(db.query('SELECT ?1 <= ?2 AND ?3 <= ?4 AND ?5 <= ?6 AS admitted').get(files, limits.maxSourceFiles, bytes, limits.maxSourceBytes, lines, limits.maxActiveLines)).toEqual({admitted: 1});
});

test('rewrite import belongs to rewrite domain', async () => {
  const owner = await readFile('✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🔨️modules/♻️rewriting/🦀️.rs', 'utf8');
  const consumer = await readFile('✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖌️session/📥️snapshot-import/🦀️.rs', 'utf8');
  expect(owner).toContain('pub fn puzzle5d_rewrite_import');
  expect(consumer).not.toContain('fn puzzle5d_rewrite_import');
});

test('interaction metadata belongs to the interaction owner', async () => {
  const owner = await readFile('✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🕹️interaction/📋️manifest/🦀️.rs', 'utf8');
  const consumer = await readFile('✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🚀️app-assembly/🦀️.rs', 'utf8');
  expect(owner).toContain('pub fn puzzle5d_interaction_definition');
  expect(consumer).not.toContain('fn puzzle5d_interaction_definition');
});

test('catalog import validation belongs to geometry owner', async () => {
 const owner = await readFile('✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖌️session/📥️snapshot-import/🧬️geometry/📋️validation/🦀️.rs', 'utf8');
 expect(owner).toContain('pub fn puzzle5d_import_vec3');
});

test('interaction owner fits its effective WASI source boundary', async () => {
  const manifest = '✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🕹️interaction/📦️packages/🦀️rust/Cargo.toml';
  const crate = limitsReadCrateV1(process.cwd(), manifest)!;
  expect(crate.name).toBe('semio-s-artifact-puzzle-5d-interaction');
  const lib = crate.entries.find(entry => entry.kind === 'lib')!;
  const cfg = limitsCfgSetsV1(crate.features).find(set => set.name === 'wasm32')!.cfg;
  const inputs = await readRustSourceClosureV1([lib.path], process.cwd(), cfg, async source => { try { return await readFile(source); } catch (error) { if ((error as NodeJS.ErrnoException).code === 'ENOENT') return null; throw error; } }, {manifestDirectory: resolve(dirname(manifest)), generated: () => undefined, compilerGenerated: () => undefined});
  const {files, bytes, lines} = rustSourceCountsV1(inputs);
  const limits = effectiveCargoSourceBoundaryV1(caching.storage.sourceBoundary, crate.ownBoundary, {manifest, packageName: crate.name, target: lib.target, kind: lib.unitKind});
  using db = new Database(':memory:');
  console.info(JSON.stringify({files, bytes, lines, limits}));
  expect(db.query('SELECT ?1 <= ?2 AND ?3 <= ?4 AND ?5 <= ?6 AS admitted').get(files, limits.maxSourceFiles, bytes, limits.maxSourceBytes, lines, limits.maxActiveLines)).toEqual({admitted: 1});
});


test('rewriting owner fits its effective WASI source boundary', async () => {
  const manifest = '✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🔨️modules/♻️rewriting/📦️packages/🦀️rust/Cargo.toml';
  const crate = limitsReadCrateV1(process.cwd(), manifest)!;
  expect(crate.name).toBe('semio-s-artifact-puzzle-5d-rewriting');
  const lib = crate.entries.find(entry => entry.kind === 'lib')!;
  const cfg = limitsCfgSetsV1(crate.features).find(set => set.name === 'wasm32')!.cfg;
  const inputs = await readRustSourceClosureV1([lib.path], process.cwd(), cfg, async source => { try { return await readFile(source); } catch (error) { if ((error as NodeJS.ErrnoException).code === 'ENOENT') return null; throw error; } }, {manifestDirectory: resolve(dirname(manifest)), generated: () => undefined, compilerGenerated: () => undefined});
  const {files, bytes, lines} = rustSourceCountsV1(inputs);
  const limits = effectiveCargoSourceBoundaryV1(caching.storage.sourceBoundary, crate.ownBoundary, {manifest, packageName: crate.name, target: lib.target, kind: lib.unitKind});
  using db = new Database(':memory:');
  console.info(JSON.stringify({files, bytes, lines, limits}));
  expect(db.query('SELECT ?1 <= ?2 AND ?3 <= ?4 AND ?5 <= ?6 AS admitted').get(files, limits.maxSourceFiles, bytes, limits.maxSourceBytes, lines, limits.maxActiveLines)).toEqual({admitted: 1});
});

