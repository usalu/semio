import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { join, relative } from "node:path";
import { updates } from "./ifc-section-focus-shadow.ts";
const sha = (bytes: Uint8Array | string) => createHash("sha256").update(bytes).digest("hex");
const diff = createRequire(import.meta.url)("diff") as typeof import("diff");
assert.equal(updates.size, 1);
const tools = await Promise.all(["ifc-section-focus-shadow.ts", "ifc-section-focus-pins.json", "ifc-section-focus-patch.py", "ifc-section-focus-runtime.ts", "ifc-section-focus-core.ts", "ifc-section-focus-offset.ts", "ifc-section-focus.patch", "ifc-section-focus-build.ts", "ifc-section-focus-plan.ts"].map(async file => ({ file, sha256: sha(await readFile(join(import.meta.dirname, file))) })));
const changes = [], patches = [];
for (const [file, after] of [...updates.entries()].sort(([a],[b]) => a < b ? -1 : a > b ? 1 : 0)) {
 const before = await readFile(file, "utf8"), name = relative(process.cwd(), file);
 changes.push({ file: name, from: sha(before), to: sha(after), bytes: Buffer.byteLength(after) });
 patches.push(diff.createTwoFilesPatch("a/" + name, "b/" + name, before, after, "", ""));
}
const plan = JSON.stringify({ version: 1, tools, changes }, null, 2) + "\n", patch = patches.join("");
const generated = join(import.meta.dirname, "🗑️generated");
await writeFile(join(generated, "ifc-section-focus-v2-final-plan.json"), plan, { flag: "wx" });
await writeFile(join(generated, "ifc-section-focus-v2-composed.patch"), patch, { flag: "wx" });
console.log(JSON.stringify({ plan: sha(plan), patch: sha(patch), files: changes.length }));
