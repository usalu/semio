import { createHash } from "node:crypto";
import { existsSync, lstatSync, mkdtempSync, mkdirSync, readFileSync, renameSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

const [stage, pinned, output] = Bun.argv.slice(2);
if (![stage, output].every(value => /^[a-z][a-z0-9-]*$/.test(value ?? "")) || !/^[0-9a-f]{64}$/.test(pinned ?? "")) {
  throw Error("Expected source stage, its inventory digest, and destination stage");
}
const generated = join(import.meta.dir, "🗑️generated");
const source = join(generated, stage);
const target = join(generated, output);
if (existsSync(target)) throw Error("Destination exists");
const sha = (bytes: string | Buffer) => createHash("sha256").update(bytes).digest("hex");
function verified(path: string, hash: string): Buffer {
  if (!lstatSync(path).isFile()) throw Error("Expected regular file " + path);
  const bytes = readFileSync(path);
  if (sha(bytes) !== hash) throw Error("Source hash changed for " + path);
  return bytes;
}
function replace(body: string, before: string, after: string, count: number): string {
  if (body.split(before).length !== count + 1) throw Error("Unexpected occurrence count for " + before);
  return body.replaceAll(before, () => after);
}

const rows: [string, string, string, string][] = JSON.parse(verified(join(source, "inventory.json"), pinned).toString());
const bim = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any";
const ifc = bim + "/🚪️io/📤️export/🏗️ifc/🦀️.rs";
const test = bim + "/✏️editor/🎮️commands/📤️export-model/🧪️tests/🔬️unit/🦀️.rs";
const advance = `const BCF_NUMBER_WORK: u64 = 512;

fn pay_bcf_number_work(paid: &mut u64, cx: &mut semio_framework_job::StepContext<'_>) -> bool {
    let payment = (BCF_NUMBER_WORK - *paid).min(cx.fuel_remaining());
    if payment == 0 || !cx.charge_work_units(payment) { return false; }
    *paid += payment;
    if *paid < BCF_NUMBER_WORK { return false; }
    *paid = 0;
    true
}

struct BcfFixedNumber`;
const updates = [];
const files: [string, string][] = [];
for (const path of [ifc, test]) {
  const identity = rows.find(row => row[0] === path);
  if (!identity) throw Error("Missing stage path " + path);
  const [, live, old] = identity;
  verified(path, live);
  let body = verified(join(source, "tree", path), old).toString();
  if (path === ifc) {
    body = replace(body, "struct BcfFixedNumber", advance, 1);
    body = replace(body, "number: Option<BcfFixedNumber> }", "number: Option<BcfFixedNumber>, number_work_paid: u64 }", 2);
    body = replace(body, "pending: None, number: None }))", "pending: None, number: None, number_work_paid: 0 }))", 2);
    body = replace(body, "!cx.charge_work_units(512)", "!pay_bcf_number_work(&mut self.number_work_paid, cx)", 2);
  } else {
    for (const cursor of ["camera", "clipping"]) {
      const receive = "Ok(" + cursor + ".as_mut().unwrap().prepare(&graph, read, cx))";
      body = replace(body, receive, "Ok({ assert!(cx.charge_work_units(cx.fuel_remaining().saturating_sub(17))); " +
        cursor + ".as_mut().unwrap().prepare(&graph, read, cx) })", 1);
    }
  }
  files.push([path, body]);
  updates.push([path, live, old, sha(body)]);
}
const temporary = mkdtempSync(join(generated, output + "-"));
for (const [path, body] of files) {
  const outputPath = join(temporary, "tree", path);
  mkdirSync(dirname(outputPath), { recursive: true });
  writeFileSync(outputPath, body);
}
const manifest = JSON.stringify(updates) + "\n";
writeFileSync(join(temporary, "updates.json"), manifest);
renameSync(temporary, target);
console.log(JSON.stringify({ paths: updates.length, manifest: sha(manifest) }));
