/** 🧾 Verifies terminal repo receipts for every slice of one pinned browser regression suite. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import manifest from "./ifc-browser-suite.json";
import { browserSuiteFingerprint } from "./ifc-browser-suite-evidence.ts";
import { inspectStandaloneIfcPages } from "./ifc-standalone-inventory.ts";
import { inspectCorrectedBrowserTest } from "./ifc-regression-corrected-test.ts";

const [candidateArgument, expected, ...input] = process.argv.slice(2);
const correctionPosition = input.indexOf("--corrected-test");
const correctionArgs = correctionPosition < 0 ? undefined : input.splice(correctionPosition, 3).slice(1);
const separator = input.indexOf("--sections");
const receiptArguments = separator < 0 ? input : input.slice(0, separator);
const batch = receiptArguments[0] === "--batch";
const receipts = batch ? receiptArguments.slice(1, 2) : receiptArguments;
const retries = batch ? receiptArguments.slice(2) : [];
const sectionReceipts = separator < 0 ? undefined : input.slice(separator + 1);
const sections = ["core", "fillings", "slab-inspection", "slab-cut", "slab-multicut", "draft-and-removal", "accessibility"];
if (sectionReceipts?.length === sections.length + 1) sections.push("slab-recess");
if (sectionReceipts) {
  assert.equal(sectionReceipts.length, sections.length, "Provide one terminal receipt for each acceptance section");
  assert.equal(new Set([...sectionReceipts, ...receipts, ...retries]).size, sectionReceipts.length + receipts.length + retries.length);
}
assert.ok(candidateArgument && /^[a-f0-9]{64}$/u.test(expected ?? ""));
assert.ok(receipts.length > 0 && receipts.length <= manifest.files.length);
assert.equal(new Set([...receipts, ...retries]).size, receipts.length + retries.length);
const candidate = resolve(candidateArgument);
assert.equal((await inspectStandaloneIfcPages(candidate)).sha256, expected);

if(correctionArgs)assert.ok(batch&&retries.length>0&&correctionArgs.length===2,"Corrected-test verification requires a batch and retry");
const correction=correctionArgs?await inspectCorrectedBrowserTest(correctionArgs[0]!,correctionArgs[1]!):undefined;
const currentCaseManifest = correction?.currentCaseManifest??await browserSuiteFingerprint();
const originalCaseManifest=correction?.previousCaseManifest??currentCaseManifest;
const results: Array<{ slice: number; receipt: string; cases: string[]; passed: number; assertions: number }> = [];
async function readReceipt(receipt: string, exitCode = 0): Promise<string> {
  assert.match(receipt, /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u);
  const dir = join(process.cwd(), ".cache", "f", "runs", receipt);
  const run = JSON.parse(await readFile(join(dir, "run.json"), "utf8"));
  assert.equal(run.id, receipt);
  assert.equal(run.exitCode, exitCode, "Release receipt did not end in the expected state");
  const output=join(dir,"output.log");
  try {return await readFile(output,"utf8");}
  catch(error){
    if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;
    return new TextDecoder().decode(Bun.gunzipSync(await readFile(output+".gz")));
  }
}

let entries: {receipt:string;output:string}[];
if(batch) {
  const receipt=receipts[0]!,output=await readReceipt(receipt, retries.length ? 1 : 0);
  const rows=[...output.matchAll(/^\{"slice":.+$/gmu)];
  const summaries=output.split(/\r?\n/u).filter(line=>line.startsWith('{"candidate":')&&line.includes('"outcomes":'));
  assert.equal(summaries.length,1,"The batch must have one terminal summary");
  const summary=JSON.parse(summaries[0]!);
  const outcomes: unknown[] = summary.outcomes;
  assert.ok(Array.isArray(outcomes) && outcomes.length > 0 && outcomes.length <= manifest.files.length);
  assert.ok(outcomes.every(exit => typeof exit === "number" && Number.isInteger(exit) && exit >= 0 && exit <= 255));
  assert.deepEqual(summary, {candidate, manifestSha256: expected, caseManifest: originalCaseManifest, outcomes});
  assert.equal(outcomes.filter(exit => exit !== 0).length, retries.length, "Retry count must match failed slices");
  assert.ok(rows.length>0&&rows.length<=manifest.files.length);
  if (retries.length) {
    const starts = [...output.matchAll(/^bun test v[^\r\n]+$/gmu)];
    assert.equal(starts.length, outcomes.length, "A retried batch must contain one Bun invocation per slice");
    entries = starts.map((start, index) => ({
      receipt,
      output: output.slice(start.index, starts[index + 1]?.index ?? output.length),
    }));
  } else {
    assert.equal(rows.length, outcomes.length);
    let previous = 0;
    entries = rows.map(row => {
      const end = row.index! + row[0].length;
      const section = output.slice(previous, end);
      previous = end;
      return {receipt, output: section};
    });
  }
  const replaced = new Set<number>();
  for (const retry of retries) {
    const recovered = await readReceipt(retry);
    const records = [...recovered.matchAll(/^\{"slice":.+$/gmu)];
    assert.equal(records.length, 1, "A retry receipt must cover one slice");
    const id = JSON.parse(records[0]![0]).slice;
    const index = outcomes.findIndex((_, index) => id === index + "/" + outcomes.length);
    assert.ok(index >= 0 && outcomes[index] !== 0 && !replaced.has(index), "Retry must replace a distinct failed slice");
    replaced.add(index);
    entries[index] = {receipt: retry, output: recovered};
  }
} else entries=await Promise.all(receipts.map(async receipt=>({receipt,output:await readReceipt(receipt)})));
const total=entries.length;
for (const [slice, {receipt,output}] of entries.entries()) {
  const rows = output.split(/\r?\n/u).filter(line => line.startsWith('{"slice":'));
  assert.equal(rows.length, 1, "The regression receipt has no unique authenticated slice record");
  const record = JSON.parse(rows[0]!);
  assert.equal(record.slice, slice + "/" + total);
  assert.equal(record.candidate, candidate);
  assert.equal(record.manifestSha256, expected);
  const cases = manifest.files.slice(Math.floor(slice * manifest.files.length / total), Math.floor((slice + 1) * manifest.files.length / total));
  const rerun=retries.includes(receipt);
  assert.equal(record.caseManifest, rerun?currentCaseManifest:originalCaseManifest, "Test inventory differs from the verified receipt");
  if(correction?.affectedCases.some(file=>cases.includes(file)))assert.ok(rerun,"A corrected test affects a slice that was not rerun");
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
console.log(JSON.stringify({ candidate, manifestSha256: expected, caseManifest:currentCaseManifest, files: manifest.files.length,
  passed: results.reduce((sum, row) => sum + row.passed, 0), assertions: results.reduce((sum, row) => sum + row.assertions, 0),
  receipts, ...(correction?{correctedTest:correction}:{}), ...(retries.length ? { retryReceipts: retries } : {}), ...(sectionReceipts ? { acceptedSections: sections, sectionReceipts } : {}) }));
