import {rustSourceCountsV1} from '../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🟦️.ts';
import {effectiveCargoSourceBoundaryV1} from '../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts';
import caching from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json';
import {limitsCfgSetsV1, limitsReadCrateV1} from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts';
import {readRustSourceClosureV1} from '../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🟦️.ts';
import {dirname, resolve} from 'node:path';
import {test, expect} from 'bun:test';
import {Database} from 'bun:sqlite';
import {readFile} from 'node:fs/promises';

test('rewrite inferences consumes the Jack schema without its editor', async () => {
 const manifest = await readFile('✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/Cargo.toml', 'utf8');
 using db = new Database(':memory:');
 expect(db.query('SELECT ?1 <> ?2 AS separate').get('jack-schema', 'jack-jack')).toEqual({separate: 1});
 expect(manifest).toContain('semio-s-artifact-trinity-jack-schema =');
 expect(manifest).not.toContain('semio-s-artifact-trinity-jack =');
});

test('Jack Semio content consumes a lower exchange owner', async () => {
 const content = await readFile('✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack/🪆️content/🧿️semio/📦️packages/🦀️rust/Cargo.toml', 'utf8');
 expect(content).toContain('semio-s-artifact-trinity-jack-exchange =');
 expect(content).not.toContain('semio-s-artifact-trinity-jack =');
});

test('rewrite layout does not depend on the Jack editor aggregate', async () => {
 const layout = await readFile('✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🌳️typed/🗂️layout/📦️packages/🦀️rust/Cargo.toml', 'utf8');
 expect(layout).not.toContain('semio-s-artifact-trinity-jack =');
});

test('rewrite layout WASI library does not use Jack aggregate', async () => {
 const manifest = '✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🌳️typed/🗂️layout/📦️packages/🦀️rust/Cargo.toml';
 const crate = limitsReadCrateV1(process.cwd(), manifest)!;
 const lib = crate.entries.find(entry => entry.kind === 'lib')!;
 const cfg = limitsCfgSetsV1(crate.features).find(set => set.name === 'wasm32')!.cfg;
 const inputs = await readRustSourceClosureV1([lib.path], process.cwd(), cfg, async source => { try { return await readFile(source); } catch (error) { if ((error as NodeJS.ErrnoException).code === 'ENOENT') return null; throw error; } }, {manifestDirectory: resolve(dirname(manifest)), generated: () => undefined, compilerGenerated: () => undefined});
 for (const input of inputs) {
   const source = await readFile(input.path, 'utf8');
   expect(source, input.path).not.toContain('semio_s_artifact_trinity_jack::');
 }
});

test('rewrite model error mapping uses lower Jack model', async () => {
 const manifest = await readFile('✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/🏅️standards/🔖️1/🪆️subsets/✳️any/📦️packages/🦀️rust/Cargo.toml', 'utf8');
 const source = await readFile('✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/🔨️modules/⚠️errors/🦀️.rs', 'utf8');
 expect(manifest).toContain('semio-s-artifact-trinity-jack-model =');
 expect(manifest).not.toContain('semio-s-artifact-trinity-jack =');
 expect(source).toContain('semio_s_artifact_trinity_jack_model::');
});

test('Jack exchange owner fits the effective WASI boundary', async () => {
 const manifest = '✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🔀️exchange/📦️packages/🦀️rust/Cargo.toml';
 const crate = limitsReadCrateV1(process.cwd(), manifest)!;
 expect(crate.name).toBe('semio-s-artifact-trinity-jack-exchange');
 const lib = crate.entries.find(entry => entry.kind === 'lib')!;
 const cfg = limitsCfgSetsV1(crate.features).find(set => set.name === 'wasm32')!.cfg;
 const inputs = await readRustSourceClosureV1([lib.path], process.cwd(), cfg, async source => { try { return await readFile(source); } catch (error) { if ((error as NodeJS.ErrnoException).code === 'ENOENT') return null; throw error; } }, {manifestDirectory: resolve(dirname(manifest)), generated: () => undefined, compilerGenerated: () => undefined});
 const {files, bytes, lines} = rustSourceCountsV1(inputs);
 const limits = effectiveCargoSourceBoundaryV1(caching.storage.sourceBoundary, crate.ownBoundary, {manifest, packageName: crate.name, target: lib.target, kind: lib.unitKind});
 using db = new Database(':memory:');
 console.info(JSON.stringify({files, bytes, lines, limits}));
 expect(db.query('SELECT ?1 <= ?2 AND ?3 <= ?4 AND ?5 <= ?6 AS admitted').get(files, limits.maxSourceFiles, bytes, limits.maxSourceBytes, lines, limits.maxActiveLines)).toEqual({admitted: 1});
});

test('Jack editor owner fits the effective WASI boundary', async () => {
 const manifest = '✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml';
 const crate = limitsReadCrateV1(process.cwd(), manifest)!;
 expect(crate.name).toBe('semio-s-artifact-trinity-jack-jack');
 const lib = crate.entries.find(entry => entry.kind === 'lib')!;
 const cfg = limitsCfgSetsV1(crate.features).find(set => set.name === 'wasm32')!.cfg;
 const inputs = await readRustSourceClosureV1([lib.path], process.cwd(), cfg, async source => { try { return await readFile(source); } catch (error) { if ((error as NodeJS.ErrnoException).code === 'ENOENT') return null; throw error; } }, {manifestDirectory: resolve(dirname(manifest)), generated: () => undefined, compilerGenerated: () => undefined});
 const {files, bytes, lines} = rustSourceCountsV1(inputs);
 const limits = effectiveCargoSourceBoundaryV1(caching.storage.sourceBoundary, crate.ownBoundary, {manifest, packageName: crate.name, target: lib.target, kind: lib.unitKind});
 using db = new Database(':memory:');
 console.info(JSON.stringify({files, bytes, lines, limits}));
 expect(db.query('SELECT ?1 <= ?2 AND ?3 <= ?4 AND ?5 <= ?6 AS admitted').get(files, limits.maxSourceFiles, bytes, limits.maxSourceBytes, lines, limits.maxActiveLines)).toEqual({admitted: 1});
});
