import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { join, relative, resolve } from "node:path";

const generated = resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️06/☀️08/PROCEDURAL-FEATURE-COMPLETE/🗑️generated"), source = join(generated, "poc-compact"), stage = join(generated, "s-000000");
let longest = "", entries = 0;
function walk(directory) {
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    const path = join(directory, entry.name), projected = join(stage, relative(source, path));
    if (projected.length > longest.length) longest = projected;
    entries++; if (entry.isDirectory()) walk(path);
  }
}
walk(source); assert.ok(entries > 0 && longest.length <= 256);
console.log(JSON.stringify({ entries, length: longest.length, longest }));
