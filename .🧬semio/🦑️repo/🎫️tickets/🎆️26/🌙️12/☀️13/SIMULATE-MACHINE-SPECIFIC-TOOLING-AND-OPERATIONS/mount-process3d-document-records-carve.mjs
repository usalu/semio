import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { plannedEdits } from "./stage-process3d-document-records-carve.mjs";

const mount = Bun.argv.includes("--mount");
const read = path => readFile(path).catch(error => {
    if (error.code !== "ENOENT") throw error;
    return null;
});
function verify(path, before, current) {
    if (before === null) assert.equal(current, null, path);
    else assert(current?.equals(Buffer.from(before)), path + " changed. Rebase before writing.");
}

for (const [path, before] of plannedEdits) {
    assert(resolve(path).length <= 256, path);
    verify(path, before, await read(path));
}
if (mount) {
    for (const [path, before, after] of plannedEdits) {
        verify(path, before, await read(path));
        if (before === null) await mkdir(dirname(path), {recursive: true});
        await writeFile(path, after, before === null ? {flag: "wx"} : undefined);
    }
}
console.log((mount ? "Mounted " : "Verified ") + plannedEdits.length + " Process3D document-records split files.");
