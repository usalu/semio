/** 🗂️ Exercises the actual model's layer derivation with a counted third-party comparison. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import groupBy from "lodash/groupBy.js";

const model = execFileSync("rg", ["-l", "^pub fn derive_page_layers", "✏️s/🔌️plugins/📏️layout", "-g", "*.rs"], { encoding: "utf8" }).trim();
const rows = JSON.parse(readFileSync(join(model, "..", "🧪️tests", "layer-projection.json"), "utf8")).cases;
const baseline = process.argv[2] === "--baseline";
const source = baseline ? execFileSync("git", ["show", "HEAD:" + model], { encoding: "utf8" }) : readFileSync(model, "utf8");
const thunk = source.slice(source.indexOf("pub fn derive_page_layers("), source.indexOf("/// 🗂️ The frame placed"));
assert.ok(thunk.includes("pub fn derive_page_layers("));
const scratch = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
mkdirSync(scratch, { recursive: true });
const code = join(scratch, "layer-index.rs");
const binary = join(scratch, process.platform === "win32" ? "layer-index.exe" : "layer-index");
writeFileSync(code, `
use std::cell::Cell;
thread_local! { static VISITS: Cell<usize> = const { Cell::new(0) }; }
pub struct Page { layer_ids: Vec<String>, layers: Vec<Layer>, frames: Vec<Frame> }
struct Layer { id: String, object_ids: Vec<String> }
struct Frame { id: String, layer: String }
impl Frame {
    fn id(&self) -> &str { &self.id }
    fn layer_id(&self) -> &str { VISITS.with(|reads| reads.set(reads.get() + 1)); &self.layer }
}
${thunk}
fn main() {
    let source = std::fs::read_to_string(std::env::args_os().nth(1).unwrap()).unwrap();
    let mut groups = source.lines();
    let layer_ids = groups.next().unwrap();
    let layers = layer_ids.split_ascii_whitespace().map(|id| Layer { id: id.into(), object_ids: vec!["stale".into()] }).collect();
    let frames = groups.map(|line| {
        let (id, layer) = line.split_once(' ').unwrap();
        Frame { id: id.into(), layer: layer.into() }
    }).collect();
    let mut page = Page { layer_ids: vec!["stale".into()], layers, frames };
    derive_page_layers(&mut page);
    println!("{:?}", page.layer_ids);
    println!("{:?}", page.layers.iter().map(|layer| &layer.object_ids).collect::<Vec<_>>());
    println!("{}", VISITS.with(Cell::get));
}
`);
execFileSync("rustc", ["--edition=2021", code, "-o", binary]);
const input = join(scratch, "layer-index.txt");
for (const row of rows) {
  const layers = row.layers ?? Array.from({ length: row.layerCount }, (_, at) => `l-${at}`);
  const frames = row.frames ?? Array.from({ length: row.frameCount }, (_, at) => [`f-${at}`, layers[(at * 37) % layers.length]]);
  writeFileSync(input, layers.join(" ") + "\n" + frames.map(pair => pair.join(" ")).join("\n"));
  const [parsed, ordered, reads] = execFileSync(binary, [input], { encoding: "utf8", maxBuffer: 8 * 1024 * 1024 }).split("\n");
  const groups = groupBy(frames, ([, layer]) => layer);
  assert.deepEqual(JSON.parse(parsed), layers, row.name);
  assert.deepEqual(JSON.parse(ordered), layers.map(layer => (groups[layer] ?? []).map(([id]) => id)), row.name);
  const expected = baseline ? layers.length * frames.length : layers.length ? frames.length : 0;
  assert.equal(Number(reads), expected, `${row.name}: ${reads} layer reads for ${frames.length} frames`);
  if (row.frameCount) console.log(`${row.name} used ${reads} membership reads for ${frames.length} frames in ${layers.length} layers`);
}
console.log(`${rows.length} actual Rust layer orders agree with Lodash`);
