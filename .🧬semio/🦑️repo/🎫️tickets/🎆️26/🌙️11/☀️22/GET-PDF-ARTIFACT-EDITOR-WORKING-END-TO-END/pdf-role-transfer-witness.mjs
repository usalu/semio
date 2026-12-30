import fs from "node:fs";
import assert from "node:assert/strict";
import { DatabaseSync } from "node:sqlite";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const path = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/🔗️graph-source/🦀️.rs";
const original = fs.readFileSync(process.argv[2] ?? path, "utf8");
const position = original.indexOf("impl ObjectSource for GraphSource");
const start = original.indexOf("    fn record_role(", position < 0 ? 0 : position);
const end = original.indexOf("    fn record_role_dependencies(", start);
assert.ok(start >= 0 && end > start);
const methods = original.slice(start, end);
const root = new URL(".", import.meta.url);
const fixture = JSON.parse(fs.readFileSync(new URL("pdf-role-transfer-cases.json", root), "utf8"));
const db = new DatabaseSync(":memory:");
const predictions = db.prepare("SELECT (SELECT value FROM json_each($targets) ORDER BY key DESC LIMIT 1) AS owner,max(0,json_array_length($targets)-1) AS copies");
const cases = fixture.map(row => {
  const oracle = predictions.get({ targets: JSON.stringify(row.targets) });
  assert.equal(oracle.owner, row.ownedTarget);
  assert.equal(oracle.copies, row.clones);
  return "(&[" + row.targets + "][..], &[" + row.existing + "][..], " +
    (row.ownedTarget === null ? "None" : "Some(" + row.ownedTarget + ")") + "," + row.clones + ")";
}).join(",");
const rust = [
  "use std::sync::atomic::{AtomicUsize, Ordering};",
  "static COPIES: AtomicUsize = AtomicUsize::new(0);",
  "type PdfGraphIdentity = usize;",
  "type PdfObject = [PdfGraphIdentity];",
  "struct PdfStreamRoleValue { kind: usize, bytes: Vec<u8> }",
  "impl PdfStreamRoleValue { fn kind(&self) -> usize { self.kind } }",
  "impl Clone for PdfStreamRoleValue { fn clone(&self) -> Self {",
  "    COPIES.fetch_add(1,Ordering::Relaxed); Self{kind:self.kind,bytes:self.bytes.clone()}",
  "} }",
  "struct PdfAdmittedStreamRole { dependencies: Vec<PdfGraphIdentity>, identity: PdfGraphIdentity, value: PdfStreamRoleValue }",
  "struct GraphSource { admitted_roles: Vec<PdfAdmittedStreamRole> }",
  "impl GraphSource {",
  "    fn identities_of(&self, value: &PdfObject) -> Vec<PdfGraphIdentity> { value.to_vec() }",
  "    fn generators_of(&self, identity: &PdfGraphIdentity) -> Vec<PdfGraphIdentity> { vec![identity + 100] }",
  methods,
  "}",
  "fn main() {",
  "    for (targets,existing,expected_owner,expected_copies) in [" + cases + "] {",
  "        let mut source = GraphSource { admitted_roles: existing.iter().map(|&identity| PdfAdmittedStreamRole{dependencies:vec![0],identity,value:PdfStreamRoleValue{kind:1,bytes:vec![1]}}).collect() };",
  "        let bytes = vec![243;786469]; let pointer = bytes.as_ptr();",
  "        COPIES.store(0,Ordering::Relaxed);",
  "        source.record_role(targets,PdfStreamRoleValue{kind:1,bytes});",
  "        assert_eq!(source.admitted_roles.iter().find(|row| row.value.bytes.as_ptr() == pointer).map(|row| row.identity),expected_owner);",
  "        assert_eq!(COPIES.load(Ordering::Relaxed),expected_copies);",
  "        for target in targets { let live: Vec<_> = source.admitted_roles.iter().filter(|row| row.identity==*target).collect();",
  "            assert_eq!(live.len(),1); assert_eq!(live[0].dependencies.as_slice(),[*target+100]);",
  "            assert!(live[0].value.bytes.iter().all(|byte| *byte==243));",
  "        }",
  "    }",
  "}",
].join("\n");
const binary = fileURLToPath(new URL("🗑️generated/pdf-role-transfer-witness", root));
const compiled = spawnSync("rustup", ["run", "nightly-2026-07-20", "rustc", "--edition=2024", "-o", binary, "-"], { input: rust, encoding: "utf8" });
assert.equal(compiled.status, 0, compiled.stderr || String(compiled.error));
const tested = spawnSync(binary, [], { encoding: "utf8" });
assert.equal(tested.status, 0, tested.stderr || String(tested.error));
console.log(JSON.stringify({ cases: fixture.length, owner: "exact Rust transfer and independent SQLite" }));
