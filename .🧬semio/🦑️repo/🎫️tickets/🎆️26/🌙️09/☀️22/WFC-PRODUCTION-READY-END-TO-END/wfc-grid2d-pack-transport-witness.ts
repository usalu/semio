/** 🧬️ Verifies the old browser revision wire shape against real R7 completion inputs. */
import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const { encodePackValue, packUInt } = await import(pathToFileURL(resolve("🧰️framework/🔨️modules/🎁️packs/🟦️.ts")).href);
const [tracePath, outputPath] = process.argv.slice(2);
assert(tracePath && outputPath, "provide the browser trace and generated Pack output paths");

type CapturedAdmission = { phase: string; action: string; route: string; revision: number[]; cacheRevision: number[]; assignments: number };
const marker = 'NOTE grid2d.commit.trace ';
const prefix = '[wfc-commit-trace] ';
const response = ',' + JSON.stringify(JSON.stringify("response")).slice(1, -1) + ':';
const witnessed = [];
for (const line of readFileSync(tracePath, "utf8").split("\n")) {
  if (!line.includes(marker) || !line.includes("admission") || !line.includes(prefix)) continue;
  const escaped = line.slice(line.indexOf(marker) + marker.length);
  const end = escaped.indexOf(response);
  assert(end !== -1, "admission lacks a stable response boundary");
  const entry: CapturedAdmission = JSON.parse(JSON.parse(escaped.slice(0, end) + '}"').slice(prefix.length));
  assert.equal(entry.action, "commit-fill");
  assert.equal(entry.route, "action");
  assert.deepEqual(entry.revision, entry.cacheRevision);
  assert.equal(entry.revision.length, 32);
  assert(entry.revision.every(value => Number.isInteger(value) && value >= 0 && value <= 255));

  const browser = Buffer.from(encodePackValue(JSON.parse(JSON.stringify({ args: { sourceRevision: entry.revision } }))));
  const integer = Buffer.from(encodePackValue({ args: { sourceRevision: entry.revision.map(value => packUInt(BigInt(value))) } }));
  const expected = Buffer.alloc(9 * entry.revision.length);
  entry.revision.forEach((value, index) => {
    const offset = index * 9;
    expected[offset] = 0x05;
    expected.writeDoubleLE(value, offset + 1);
  });
  assert(browser.includes(expected), "browser args must contain all 32 contiguous F64 octets");
  assert(!integer.includes(expected), "explicit integer carriers must use different Pack tags");
  if (witnessed.length === 0) writeFileSync(outputPath, browser);
  witnessed.push({ locale: line.split(" ")[1]?.split("/")[0], assignments: entry.assignments, revisionBytes: entry.revision.length, floatEncodedBytes: expected.length, firstFloat: expected.subarray(0, 9).toString("hex"), browserBytes: browser.length, integerBytes: integer.length });
}
for (const locale of ["en", "de"]) assert(witnessed.some(row => row.locale === locale && row.assignments === 383), `missing 383 assignments for ${locale}`);
console.log(JSON.stringify(witnessed, null, 2));
