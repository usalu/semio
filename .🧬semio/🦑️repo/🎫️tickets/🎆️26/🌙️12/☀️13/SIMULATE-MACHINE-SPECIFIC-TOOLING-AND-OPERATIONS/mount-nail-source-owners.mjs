import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname } from "node:path";
import { plannedEdits as editor } from "./stage-process3d-edit-store-owner.mjs";
import { plannedEdits as columns } from "./stage-sqlite-float-column-owner.mjs";
const edits=[...editor,...columns];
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
console.log("Mounted " + edits.length + " editor store and SQLite column source ownership changes.");
