import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname } from "node:path";
import { plannedEdits as edits } from "./compose-cnc-router-slot-full.mjs";
assert.equal(new Set(edits.map(([path]) => path)).size, edits.length);
const read = path => readFile(path, undefined).catch(error => {
    if (error.code !== "ENOENT") throw error;
    return null;
});
function matches(live,before) { return before===null ? live===null : live!==null&&live.equals(Buffer.from(before)); }
for (const [path, before] of edits) assert(matches(await read(path),before),path);
for (const [path, before, after] of edits) {
    await mkdir(dirname(path), {recursive: true});
    assert(matches(await read(path),before),path);
    await writeFile(path, after, {flag: before === null ? "wx" : "w"});
}
console.log("Mounted " + edits.length + " CNC router slot changes.");
