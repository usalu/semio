import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import Parser from "web-tree-sitter";
import Ajv from "ajv";
import { Box3, Vector3 } from "three";

const shooting = "✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any";
const files = [
  "🚪️io/📝️text/📸️snapshot/🦀️.rs",
  "✏️editor/🎮️commands/🖨️export/🦀️.rs",
  "✏️editor/🎮️commands/🖨️export/🧪️tests/🔬️unit/🦀️.rs",
  "✏️editor/🎮️commands/📷️shot/🦀️.rs",
  "✏️editor/🎮️commands/📷️shot/🧪️tests/🔬️field-value-contract/🦀️.rs",
  "✏️editor/📌️panels/🔍️inspection/🦀️.rs",
  "✏️editor/📌️panels/🔍️inspection/🧪️tests/🔬️semantic-contract/🦀️.rs",
  "✏️editor/🗣️terminology/🦀️.rs",
  "✏️editor/🫧️transient/🦀️.rs",
  "✏️editor/🎭️modes/✏️edit/🪟️windows/🎥️scene/🦀️.rs",
  "🧬️schema/🧪️tests/🔬️unit/🦀️.rs",
];
await Parser.init();
const parser = new Parser();
const grammar = await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm")));
parser.setLanguage(grammar);
for (const path of files) {
  const tree = parser.parse(await readFile(`${shooting}/${path}`, "utf8"));
  try { assert(!tree.rootNode.hasError(), `Rust syntax error in ${path}`); }
  finally { tree.delete(); }
}
parser.delete();

const host = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost";
const load = async (path: string) => JSON.parse(await readFile(path, "utf8"));
const schema = await load(`${host}/🧬️schema/📤️export-request/🔣️.json`);
const fixture = await load(`${shooting}/🧬️schema/🧪️tests/🧫️fixtures/🧩️shot-request/🔣️.json`);
const validate = new Ajv({ strict: false }).compile(schema);
const format = { format: "svg", width: 256, height: 256, camera: { projection: "orthographic", position: [0, -20, 0], target: [0, 0, 0], zoom: 1 } };
let requests = 0;
for (const candidate of fixture.cases) {
  if (candidate.missing) continue;
  const sources = candidate.expected.map(({ position, ...source }) => ({ ...source, transform: { position, rotation: [0, 0, 0, 1], scale: [1, 1, 1] } }));
  assert(validate({ ...format, sources }), JSON.stringify(validate.errors));
  requests++;
}
const bounds = new Box3();
for (const { origin } of [fixture.first, fixture.second]) {
  bounds.union(new Box3(new Vector3(-1, -1, -1), new Vector3(1, 1, 1)).translate(new Vector3(...origin)));
}
assert.deepEqual(bounds.getCenter(new Vector3()).toArray(), [5, 0, 0]);
const transient = await load(`${shooting}/✏️editor/🫧️transient/🧬️schema/🔣️.json`);
const checkReports = new Ajv({ strict: false }).compile(transient);
const reports = Array.from({ length: 512 }, (_, index) => ({ token: index.toString(16).padStart(16, "0"), layers: [], truncated: true, bounds: [0, 0, 0, 1, 1, 1] }));
assert(checkReports({ models: reports, viewport: [] }));
assert(!checkReports({ models: [...reports, reports[0]], viewport: [] }));
console.log(JSON.stringify({ syntaxFiles: files.length, rendererRequests: requests, assemblyCenter: [5, 0, 0] }));
