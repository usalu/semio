import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname } from "node:path";
import { plannedEdits as edits } from "./stage-process3d-capability-rules-owner.mjs";
assert.equal(new Set(edits.map(([path]) => path)).size, edits.length);
const read = path => readFile(path, "utf8").catch(error => {
    if (error.code !== "ENOENT") throw error;
    return null;
});
for (const [path, before] of edits) assert.equal(await read(path), before, path);
for (const [path, before, after] of edits) {
    await mkdir(dirname(path), {recursive: true});
    assert.equal(await read(path), before, path);
    await writeFile(path, after, {flag: before === null ? "wx" : "w"});
}
console.log("Mounted " + edits.length + " capability rule source ownership changes.");
