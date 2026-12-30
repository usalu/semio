import {expect, test} from 'bun:test';
import {Database} from 'bun:sqlite';
import {readFile} from 'node:fs/promises';
import {dirname, join, resolve} from 'node:path';
import {limitsCfgSetsV1, limitsReadCrateV1} from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts';
import {readRustSourceClosureV1, rustSourceCountsV1} from '../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🟦️.ts';
import retained from './retained-publication-boundary.cases.json';
import bitmap from './bitmap-source-boundary.cases.json';

import spatial from './wfc-spatial-source-boundary.cases.json';
import grid from './wfc-grid-source-boundary.cases.json';

import rewriting from './rewriting-opcodes-source-boundary.cases.json';

import deletion from './puzzle-delete-work-source-boundary.cases.json';

for (const cases of [retained, bitmap, spatial, grid, rewriting, deletion]) test(cases.owners[0].package + ' owners fit separate WASI source budgets', async () => {
  using db = new Database(':memory:');
  const bound = db.query('SELECT ?1 <= ?2 AND ?3 <= ?4 AND ?5 <= ?6 AS admitted');
  const actual = [];
  for (const owner of cases.owners) {
    const manifest = join(cases.directory, owner.directory, '📦️packages/🦀️rust/Cargo.toml');
    const crate = limitsReadCrateV1(process.cwd(), manifest);
    if (!crate) {
      actual.push({package: owner.package, admitted: null});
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
    const {maxSourceFiles, maxSourceBytes, maxActiveLines} = crate.boundary;
    actual.push({package: owner.package, admitted: bound.get(files, maxSourceFiles, bytes, maxSourceBytes, lines, maxActiveLines)});
  }
  expect(actual).toEqual(cases.owners.map(owner => ({package: owner.package, admitted: {admitted: 1}})));
});

test("rewriting opcode owners cover the same canonical mutation identities", async () => {
  using db = new Database(":memory:");
  db.exec("CREATE TABLE protocol (kind TEXT PRIMARY KEY, tag INTEGER UNIQUE); CREATE TABLE binary_owner (module TEXT PRIMARY KEY, kind TEXT UNIQUE); CREATE TABLE text_owner (module TEXT PRIMARY KEY, kind TEXT UNIQUE)");
  const [binary, text] = rewriting.owners.slice(1).map(owner => join(rewriting.directory, owner.directory));
  const protocol = await readFile(join(binary, "📡️.protocol.semio"), "utf8");
  const addProtocol = db.query("INSERT INTO protocol VALUES (?1, ?2)");
  for (const match of protocol.matchAll(/^record ([a-z0-9-]+) tag=(\d+)$/gm)) addProtocol.run(match[1], Number(match[2]));
  for (const [table, directory, pattern] of [
    ["binary_owner", binary, /tag_u8\(include_str!\("\.\.\/📡️\.protocol\.semio"\), "([a-z0-9-]+)"\)/],
    ["text_owner", text, /TEXT_OPCODE: &str = "([a-z0-9-]+)";/],
  ] as const) {
    const root = join(directory, "📦️packages/🦀️rust");
    const assembly = await readFile(join(root, "🦀️.rs"), "utf8");
    const add = db.query("INSERT INTO " + table + " VALUES (?1, ?2)");
    for (const match of assembly.matchAll(/^#\[path = "([^"]+)"\]\npub mod (\w+);$/gm)) {
      const file = await readFile(resolve(root, match[1]), "utf8");
      add.run(match[2], file.match(pattern)?.[1] ?? "");
    }
  }
  expect(db.query("SELECT COUNT(*) AS count FROM protocol").get()).toEqual({count: 20});
  expect(db.query("SELECT COUNT(*) AS count FROM binary_owner JOIN text_owner USING(module, kind) JOIN protocol USING(kind)").get()).toEqual({count: 20});
});
