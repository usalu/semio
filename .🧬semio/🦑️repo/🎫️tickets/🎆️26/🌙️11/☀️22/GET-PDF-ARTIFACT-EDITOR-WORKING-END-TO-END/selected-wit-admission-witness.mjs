import assert from "node:assert/strict";
import fs from "node:fs";
import { DatabaseSync } from "node:sqlite";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const read = name => fs.readFileSync(new URL(name, import.meta.url), "utf8");
const bridge = read("🗑️generated/selected-wit-composed.rs");
const extract = name => {
  const start = bridge.indexOf("fn " + name + "(");
  assert.notEqual(start, -1, name);
  return bridge.slice(start, bridge.indexOf("\n}", start) + 2);
};
const admission = ["origin_number", "admit_wit_timer", "admit_selected_wit_effect", "admit_wit_effects"].map(extract).join("\n");
assert.match(bridge, /admit_wit_effects\(&result.effects\)\?;\s*}\s*Ok\(PreparedWitTurn/);
const db = new DatabaseSync(":memory:");
const numeric = db.prepare("SELECT ($text != '' AND $text NOT GLOB '*[^0-9]*' AND ($text = '0' OR $text NOT LIKE '0%') AND (length($text) < 20 OR (length($text) = 20 AND $text <= '18446744073709551615'))) AS valid");
const extent = db.prepare("SELECT min($x, $y, $z) >= 1 AND max($x, $y, $z) <= 4096 AS valid");
const valid = ([type, x, y, z]) => {
  switch (type) {
    case "ordinary": return true;
    case "timer": return x;
    case "origin": return [x, y].every(text => Boolean(numeric.get({ text }).valid));
    case "selected": return Boolean(extent.get({ x, y, z }).valid);
    default: throw Error("unrecognized fixture");
  }
};
const rustEffect = ([type, x, y, z]) => {
  switch (type) {
    case "ordinary": return "Effect::Notify";
    case "timer": return "Effect::SetTimer{id:" + (x ? "1" : "2") + "}";
    case "origin": return "Effect::LoadOperationDocument{origin:Origin{operation:" + JSON.stringify(x) +
      ".into(),generation:" + JSON.stringify(y) + ".into()}}";
    case "selected": return 'Effect::DownloadSelectedMediaExport{port:"x".repeat(' + x + '),parent_document_id:"y".repeat(' + y +
      '),selector:semio_framework::kernel::SelectedMediaExportSelector::Attachment{id:"z".repeat(' + z + ')}}';
    default: throw Error("unrecognized fixture");
  }
};
const controls = JSON.parse(read("selected-wit-admission-cases.json"));
const tests = controls.map(({ rows, accept }) => {
  assert.equal(rows.every(valid), accept);
  return "assert_eq!(admit_wit_effects(&[" + rows.map(rustEffect).join(",") + "]).is_ok()," + accept + ");";
});
const shim = [
  "mod semio_framework {",
  "   #[derive(Debug)] pub struct Fault;",
  "   pub enum FaultOrigin { Framework }",
  "   pub struct FaultCode;",
  "   impl FaultCode { pub fn new(_: &str) -> Self { Self } }",
  "   impl Fault { pub fn new(_: FaultOrigin, _: FaultCode, _: &str) -> Self { Self } }",
  "   pub mod kernel { pub enum SelectedMediaExportSelector { Attachment { id: String } } }",
  "}",
  "struct Origin { operation: String, generation: String }",
  "enum Effect { Notify, SetTimer { id: u64 }, LoadOperationDocument { origin: Origin },",
  "  DownloadSelectedMediaExport { port: String, parent_document_id: String, selector: semio_framework::kernel::SelectedMediaExportSelector } }",
  "fn staging_fault(_: &str) -> semio_framework::Fault { semio_framework::Fault }",
  "struct Timers;",
  "impl Timers { fn contains(&self, id: u64) -> bool { id == 1 } }",
  "thread_local! { static ARMED_TIMERS: std::cell::RefCell<Timers> = const { std::cell::RefCell::new(Timers) }; }",
].join("\n");
const path = fileURLToPath(new URL("🗑️generated/selected-wit-admission-witness", import.meta.url));
const built = spawnSync("rustup", ["run", "nightly-2026-07-20", "rustc", "--edition=2024", "-o", path, "-"],
  { input: shim + "\n" + admission + "\nfn main(){\n" + tests.join("\n") + "\n}", encoding: "utf8" });
assert.equal(built.status, 0, built.stderr || String(built.error));
const tested = spawnSync(path, [], { encoding: "utf8" });
assert.equal(tested.status, 0, tested.stderr || String(tested.error));
console.log(JSON.stringify({ cases: controls.length, mixedAdmission: "exact Rust source and independent SQLite" }));
