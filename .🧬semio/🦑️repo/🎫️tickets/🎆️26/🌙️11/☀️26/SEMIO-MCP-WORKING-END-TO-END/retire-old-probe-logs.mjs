import assert from "node:assert/strict";
import { readdirSync, readFileSync, lstatSync, statfsSync, unlinkSync } from "node:fs";
import { join } from "node:path";

const root = import.meta.dirname;
const generated = join(root, "🗑️generated");
const cutoff = new Date(2026, 11, 19).getTime();
const apply = process.argv.includes("--apply");
assert(lstatSync(generated).isDirectory());

function reports(directory) {
  return readdirSync(directory, { withFileTypes: true }).flatMap(entry => {
    const path = join(directory, entry.name);
    if (entry.isDirectory() && path !== generated) return reports(path);
    return entry.isFile() && entry.name.endsWith(".md") ? [readFileSync(path, "utf8")] : [];
  });
}

function freeBytes() {
  const statistics = statfsSync(generated, { bigint: true });
  return Number(statistics.bavail * statistics.bsize);
}

const evidence = reports(root).join("\n");
const before = freeBytes();
let files = 0;
let allocatedBytes = 0;
for (const item of readdirSync(generated, { withFileTypes: true })) {
  if (!item.isFile() || !/\.(log|err|ast)$/u.test(item.name) || evidence.includes(item.name)) continue;
  const path = join(generated, item.name);
  const file = lstatSync(path);
  if (!file.isFile() || file.nlink !== 1 || file.mtimeMs >= cutoff) continue;
  if (apply) unlinkSync(path);
  files++;
  allocatedBytes += file.blocks * 512;
}
console.log(JSON.stringify({ applied: apply, files, allocatedBytes, availableBefore: before, availableAfter: freeBytes() }));
