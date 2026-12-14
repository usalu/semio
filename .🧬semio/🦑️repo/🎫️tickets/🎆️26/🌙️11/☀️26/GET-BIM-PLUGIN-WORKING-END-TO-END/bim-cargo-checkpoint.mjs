import { closeSync, existsSync, fstatSync, openSync, readFileSync, readSync } from "node:fs";
import { join } from "node:path";
import assert from "node:assert/strict";

const [run] = process.argv.slice(2);
assert.match(run, /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u);
const directory = join(process.cwd(), ".cache", "f", "runs", run);
const metadataFile = join(directory, "run.json");
const metadata = existsSync(metadataFile) ? JSON.parse(readFileSync(metadataFile, "utf8")) : undefined;
const buffer = Buffer.alloc(96 * 1024);
const log = openSync(join(directory, "output.log"), "r");
let bytes, total;
try {
  total = fstatSync(log).size;
  const start = Math.max(0, total - buffer.length);
  bytes = readSync(log, buffer, 0, total - start, start);
} finally {
  closeSync(log);
}
const lines = buffer.subarray(0, bytes).toString("utf8").replace(/\x1b\[[0-9;]*m/gu, "").split(/\r?\n/u);
const stages = lines.filter(line => /^\s*(Checking|Compiling) /u.test(line)).slice(-8).map(line => line.trim().slice(0, 170));
const diagnostics = lines.filter(line => /^error(?:\[[A-Z0-9]+\]|:)|^\[capacity\] |^\[warden\]/u.test(line)).slice(-8).map(line => line.slice(0, 210));
console.log(JSON.stringify({ run, state: metadata?.state ?? "record pending", exitCode: metadata?.exitCode ?? null, logBytes: total, stages, diagnostics }));
