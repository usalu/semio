import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname } from "node:path";
import { plannedEdits as json } from "./stage-artifact-json-source-owner.mjs";
import { plannedEdits as sqlite } from "./stage-sqlite-measure-write-owner.mjs";

const edits = [...json, ...sqlite];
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
console.log("Mounted " + edits.length + " artifact JSON and SQLite measure source ownership changes.");
