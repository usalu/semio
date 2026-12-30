/** 🧾 Verifies terminal repo receipts for every slice of one pinned browser regression suite. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import manifest from "./ifc-browser-suite.json";
import { inspectStandaloneIfcPages } from "./ifc-standalone-inventory.ts";

const [candidateArgument, expected, ...input] = process.argv.slice(2);
const separator = input.indexOf("--sections");
const receipts = separator < 0 ? input : input.slice(0, separator);
const sectionReceipts = separator < 0 ? undefined : input.slice(separator + 1);
const sections = ["core", "fillings", "slab-inspection", "slab-cut", "slab-multicut", "draft-and-removal", "accessibility"];
if (sectionReceipts?.length === sections.length + 1) sections.push("slab-recess");
if (sectionReceipts) {
  assert.equal(sectionReceipts.length, sections.length, "Provide one terminal receipt for each acceptance section");
  assert.equal(new Set([...sectionReceipts, ...receipts]).size, sectionReceipts.length + receipts.length);
}
assert.ok(candidateArgument && /^[a-f0-9]{64}$/u.test(expected ?? ""));
assert.ok(receipts.length > 0 && receipts.length <= manifest.files.length);
assert.equal(new Set(receipts).size, receipts.length);
const candidate = resolve(candidateArgument);
assert.equal((await inspectStandaloneIfcPages(candidate)).sha256, expected);
const total = receipts.length;
const results: Array<{ slice: number; receipt: string; cases: string[]; passed: number; assertions: number }> = [];
let caseManifest: string | undefined;
async function readReceipt(receipt: string): Promise<string> {
  assert.match(receipt, /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u);
  const dir = join(process.cwd(), ".cache", "f", "runs", receipt);
  const run = JSON.parse(await readFile(join(dir, "run.json"), "utf8"));
  assert.equal(run.id, receipt);
  assert.equal(run.exitCode, 0, "A release check did not finish successfully");
  return readFile(join(dir, "output.log"), "utf8");
}

for (const [slice, receipt] of receipts.entries()) {
  const output = await readReceipt(receipt);
  const rows = output.split(/\r?\n/u).filter(line => line.startsWith('{"slice":'));
  assert.equal(rows.length, 1, "The regression receipt has no unique authenticated slice record");
  const record = JSON.parse(rows[0]!);
  assert.equal(record.slice, slice + "/" + total);
  assert.equal(record.candidate, candidate);
  assert.equal(record.manifestSha256, expected);
  assert.match(record.caseManifest, /^[a-f0-9]{64}$/u);
  caseManifest ??= record.caseManifest;
  assert.equal(record.caseManifest, caseManifest, "Test sources changed between slices");
  const cases = manifest.files.slice(Math.floor(slice * manifest.files.length / total), Math.floor((slice + 1) * manifest.files.length / total));
  assert.deepEqual(record.cases, cases, "Unexpected test files in the requested slice");
  assert.doesNotMatch(output, /^\s*[1-9]\d*\s+(?:skip|fail)\s*$/mu);
  const passed = Number(output.match(/^\s*(\d+) pass\s*$/mu)?.[1]);
  const assertions = Number(output.match(/^\s*(\d+) expect\(\) calls\s*$/mu)?.[1]);
  const files = Number(output.match(/^Ran \d+ tests? across (\d+) files?\./mu)?.[1]);
  assert.equal(files, cases.length);
  assert.ok(passed >= cases.length && assertions > 0);
  results.push({ slice, receipt, cases, passed, assertions });
}
if (sectionReceipts) {
  for (const [index, receipt] of sectionReceipts.entries()) {
    const output = await readReceipt(receipt);
    const matching = output.split(/\r?\n/u).filter(line => line.includes('"completedSection":'));
    assert.equal(matching.length, 1, "Missing terminal acceptance section");
    assert.deepEqual(JSON.parse(matching[0]!), {
      candidate, manifestSha256: expected, completedSection: sections[index],
    });
  }
}
assert.equal((await inspectStandaloneIfcPages(candidate)).sha256, expected);
console.log(JSON.stringify({ candidate, manifestSha256: expected, caseManifest, files: manifest.files.length,
  passed: results.reduce((sum, row) => sum + row.passed, 0), assertions: results.reduce((sum, row) => sum + row.assertions, 0),
  receipts: results.map(({ receipt }) => receipt), ...(sectionReceipts ? { acceptedSections: sections, sectionReceipts } : {}) }));
