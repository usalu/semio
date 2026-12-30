import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const dir = dirname(fileURLToPath(import.meta.url));
const fixture = JSON.parse(await readFile(join(dir, "specular-record.fixture.json"), "utf8"));
const source = resolve("🌎️hub/🧩️compositions/🔊️acoustic/🧩️component/📊️specular-result.rs");
const generated = join(dir, "🗑️generated");
const fields = ["clarity50", "clarity80", "definition50", "direct_to_reverberant", "centre_time"];
const frequencies = [125, 250, 500, 1000, 2000, 4000];
function metrics(row) {
  const values = fields.map((name, index) => name + ": " + (row[index] === null ? "None" : "Some(" + row[index] + "f64)"));
  return "SpecularMetrics { " + values.join(", ") + " }";
}
const result = [
  "model: " + JSON.stringify(fixture.model),
  "source_id: " + JSON.stringify(fixture.sourceId) + ".into()",
  "receiver_id: " + JSON.stringify(fixture.receiverId) + ".into()",
  "max_order: " + fixture.maxOrder,
  "path_count: " + fixture.pathCount,
  "broadband: " + metrics(fixture.rows[0]),
  "bands: [" + frequencies.map((frequency, index) => "SpecularBand { frequency: " + frequency + ", metrics: " + metrics(fixture.rows[index + 1]) + " }").join(", ") + "]",
];
const program = [
  "#[path = " + JSON.stringify(source) + "] mod record;",
  "use semio_acoustic_simulation::specular::{SpecularAnalysis, SpecularBand, SpecularMetrics};",
  "fn main() {",
  "    let result = SpecularAnalysis { " + result.join(", ") + " };",
  "    let bytes = record::encode(&result).unwrap();",
  "    assert_eq!(record::decode(&bytes).unwrap(), result);",
  "    std::fs::write(std::env::args_os().nth(1).unwrap(), bytes).unwrap();",
  "}",
].join("\n");
await mkdir(generated, { recursive: true });
await writeFile(join(generated, "spec-record.rs"), program);
