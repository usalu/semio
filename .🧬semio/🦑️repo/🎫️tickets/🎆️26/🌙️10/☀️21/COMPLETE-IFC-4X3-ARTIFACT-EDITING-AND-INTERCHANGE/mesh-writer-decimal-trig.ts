import Decimal from "decimal.js";
import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";

const decimal = Decimal.clone({precision: 80});
Math.sin = value => value === 0 ? value : new decimal(value.toPrecision(65)).sin().toNumber();
Math.cos = value => value === 0 ? 1 : new decimal(value.toPrecision(65)).cos().toNumber();

const capture = resolve(import.meta.dirname,"mesh-writer-words.ts");
const path = process.argv[2];
assert.ok(path, "Pass the frozen mesh cases");
const expected = JSON.parse(await readFile(path, "utf8")).cases;
const chunks: string[] = [];
const write = process.stdout.write;
process.stdout.write = (chunk: string | Uint8Array) => {
  chunks.push(chunk.toString());
  return true;
};
try {
  await import(pathToFileURL(capture).href);
} finally {
  process.stdout.write = write;
}
const rows = JSON.parse(chunks.join("")).cases;
for (const row of rows) {
  const prior = expected.find(candidate => candidate.kind === row.kind && candidate.reflected === row.reflected);
  console.log(`${row.kind} ${row.reflected ? "reflected" : "identity"} ${row.sha256 === prior.sha256 ? "matches" : "differs"}`);
}
