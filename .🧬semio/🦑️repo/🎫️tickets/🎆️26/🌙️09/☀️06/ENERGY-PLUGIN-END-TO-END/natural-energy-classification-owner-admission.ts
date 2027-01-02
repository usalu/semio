import { readFileSync, existsSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { createRustSourceAnalysisV1, readRustSourceClosureV1, rustSourceCountsV1, rustEmbeddedCeilingV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const root = process.cwd();
const ticket = resolve(root, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END");
const base = resolve(root, "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🧬️original/🌉️bridge");
const entry = resolve(base, "🦀️.rs");
const classifier = resolve(base, "🗂️classification/🦀️.rs");
const owner = resolve(base, "🗂️classification/🔗️original.rs");
const law = resolve(base, "🧪️tests/🔗️original.rs");
if (existsSync(owner) || existsSync(law)) throw new Error("destination already exists");
const source = readFileSync(classifier, "utf8");
const before = "#[derive(Clone,Copy,Debug,PartialEq,Eq)]\npub enum EnergyJsonFormat";
if (!source.includes(before)) throw new Error("classifier derive preimage changed");
const overlay = new Map<string, Uint8Array>([
  [entry, Buffer.from(readFileSync(entry, "utf8") + '\n#[path = "🗂️classification/🔗️original.rs"]\npub mod original_classification;\n#[cfg(test)]\n#[path = "🧪️tests/🔗️original.rs"]\nmod original_classification_law;\n')],
  [classifier, Buffer.from(source.replace(before, "#[derive(Clone,Copy,Debug,PartialEq,Eq,semio_framework_value::RetireOwned)]\npub enum EnergyJsonFormat"))],
  [owner, readFileSync(resolve(ticket, "natural-energy-classification-owner-stage.rs"))],
  [law, readFileSync(resolve(ticket, "natural-energy-classification-owner-law.rs"))],
]);
let failed = false;
for (const target of ["native", "wasm"]) for (const test of [false, true]) {
  const cfg = target === "native" ? ["target_arch=aarch64", "target_os=macos", "target_family=unix", "target_vendor=apple", "unix", "target_pointer_width=64", "target_endian=little", "panic=abort", "debug_assertions"] : ["target_arch=wasm32", "target_os=unknown", "target_family=wasm", "target_pointer_width=32", "target_endian=little", "panic=abort", "debug_assertions"];
  if (test) cfg.push("test");
  const paths = await readRustSourceClosureV1([entry], root, cfg, async path => {
    const value = overlay.get(resolve(path));
    if (value) return value;
    try { return readFileSync(path); } catch { return null; }
  }, { manifestDirectory: resolve(base, "📦️packages/🦀️rust"), generated() {}, compilerGenerated() {} }, createRustSourceAnalysisV1(), false);
  const counts = rustSourceCountsV1(paths);
  const pass = counts.bytes <= 262144 && counts.files <= 32 && counts.lines <= 4000 && counts.embedded.bytes <= rustEmbeddedCeilingV1.bytes && counts.embedded.files <= rustEmbeddedCeilingV1.files;
  console.log(JSON.stringify({target, test, counts, pass}));
  failed ||= !pass;
}
if (failed) process.exitCode = 1;
