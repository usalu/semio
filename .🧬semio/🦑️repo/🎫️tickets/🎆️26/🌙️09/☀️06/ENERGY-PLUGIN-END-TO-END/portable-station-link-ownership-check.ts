import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { Database } from "bun:sqlite";
import Parser from "web-tree-sitter";
import { readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const paths = ["✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎛️retained-commands/🧬️original/🦀️.rs", "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎛️retained-commands/🧬️original/🌧️station.rs", "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/⚡️simulation/🌦️epw-binding/🦀️.rs", "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/⚡️simulation/🌦️epw-binding/🧪️tests/🔬️unit/🦀️.rs", "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎛️retained-commands/🦀️.rs", "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🔍️inspector-and-verb-laws/🦀️.rs", "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/⚡️simulation/🫧️transient/🦀️.rs", "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/⚡️simulation/🦀️.rs", "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️simulation-session/🌦️weather/🌧️station-scan.rs", "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️simulation-session/🌦️weather/🌧️station-scan-test.rs"];
const fixture = await Bun.file("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🔍️inspector-and-verb-laws/station-extent.json").json();
const db = new Database(":memory:");
const admission = db.query("select case when ?1 and ?2 > ?3 then null else 1 end value");
for (const row of fixture.cases) {
  assert.deepEqual(admission.get(Number(row.readsGeometry), 41, 40), {value:row.expectedAboveLimit}, row.name);
  assert.deepEqual(admission.get(Number(row.readsGeometry), 40, 40), {value:fixture.expectedWithinLimit}, row.name);
}
db.close();
await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"))));
for (const path of paths) {
  const tree = parser.parse(await Bun.file(path).text());
  assert.equal(tree.rootNode.hasError(), false, path);
}
const root = process.cwd();
const editor = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
for (const owner of [editor, editor + "/🎭️modes/✏️edit/🪟️windows/⚡️simulation"]) {
  const manifest = resolve(owner, "📦️packages/🦀️rust/Cargo.toml");
  if (!(await Bun.file(manifest).exists())) continue;
  for (const cfg of [[], ["test", "debug_assertions"]]) {
    const files = await readRustSourceClosureV1([resolve(owner, "🦀️.rs")], root, cfg, path => readFile(path).catch(() => null), { manifestDirectory: dirname(manifest), generated() {}, compilerGenerated() {} });
    const counts = rustSourceCountsV1(files);
    console.log(JSON.stringify({ owner, test: cfg.includes("test"), counts }));
    assert.ok(counts.lines <= 4000, JSON.stringify(counts));
  }
}
console.log(`Eight SQLite admission checks and ${paths.length} Rust syntax trees passed`);
