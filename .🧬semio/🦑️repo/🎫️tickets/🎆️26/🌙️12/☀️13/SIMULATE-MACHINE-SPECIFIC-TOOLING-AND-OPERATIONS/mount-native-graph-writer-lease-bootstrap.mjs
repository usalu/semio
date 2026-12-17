import assert from "node:assert/strict";
import { readFile,writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { plannedEdits } from "./stage-native-graph-writer-lease-bootstrap.mjs";

assert(plannedEdits.every(([path])=>Buffer.byteLength(resolve(path))<=256));
for(const [path,before] of plannedEdits) assert.equal(await readFile(path,"utf8"),before,path);
for(const [path,before,after] of plannedEdits){
    assert.equal(await readFile(path,"utf8"),before,path);
    await writeFile(path,after);
    assert.equal(await readFile(path,"utf8"),after,path);
}
console.log("Mounted the writer-only authenticated graph lease bootstrap across "+plannedEdits.length+" guarded paths.");
