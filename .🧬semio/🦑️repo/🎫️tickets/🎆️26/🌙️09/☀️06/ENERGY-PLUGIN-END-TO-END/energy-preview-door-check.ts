import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { Database } from "bun:sqlite";
import Parser from "web-tree-sitter";
import {readRustSourceClosureV1, rustSourceCountsV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const sourcePath = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔀️file-transfer/🦀️.rs";
const testPath = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔀️file-transfer/🧪️tests/🔬️unit/🦀️.rs";
const manifest = resolve("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔀️file-transfer/📦️packages/🦀️rust/Cargo.toml");
const fixture = await Bun.file("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔀️file-transfer/🧪️tests/🔬️unit/preview-doors.json").json();
const db = new Database(":memory:");
const rows = db.query(`select json_extract(value, '$[0]') x, -json_extract(value, '$[2]') y from json_each(?) order by key`).all(JSON.stringify(fixture.doorVerticesMeters)) as { x: number; y: number }[];
assert.deepEqual(rows.map(({ x, y }) => [x, y]), fixture.expectedSvgPoints);
const bounds = db.query(`select max(0, max(json_extract(value, '$[0]'))) - min(0, min(json_extract(value, '$[0]'))) width, max(json_extract(value, '$[2]')) height from json_each(?)`).get(JSON.stringify(fixture.doorVerticesMeters)) as { width: number; height: number };
assert.equal(bounds.height, 1.75);
const projection = rows.reduce((area, row, index) => {
  const next = rows[(index + 1) % rows.length]!;
  return area + row.x * next.y - next.x * row.y;
}, 0);
assert.equal(Math.abs(projection) / 2, 1.75);
db.close();
await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"))));
for (const path of [sourcePath, testPath]) {
  const tree = parser.parse(await Bun.file(path).text());
  assert.equal(tree.rootNode.hasError(), false, path);
}
const root = process.cwd();
for (const cfg of [[], ["test", "debug_assertions"]]) {
  const inputs = await readRustSourceClosureV1([resolve(sourcePath)], root, cfg, path => readFile(path).catch(() => null), { manifestDirectory: dirname(manifest), generated() {}, compilerGenerated() {} });
  const counts = rustSourceCountsV1(inputs);
  assert.ok(counts.lines <= 4000, JSON.stringify(counts));
  console.log(JSON.stringify({ test: cfg.includes("test"), counts }));
}
console.log("SQLite projection, winding area, Rust grammar, native source closure");
