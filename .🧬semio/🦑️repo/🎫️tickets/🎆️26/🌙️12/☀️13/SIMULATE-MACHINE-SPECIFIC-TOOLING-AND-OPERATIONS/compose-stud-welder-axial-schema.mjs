import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";

const base=Bun.argv.includes("--with-floor-joint")?(await import("./compose-floor-saw-joint-full.mjs")).plannedEdits:[];
const prefix=new Map(base.map(([path,,after])=>[path,after]));
const first=new Map(base.map(([path,before])=>[path,before]));
globalThis.studWelderPrefix=prefix;

const layers=["process3d-electric-current-unit","stud-welder-axial-records","stud-welder-axial-wire","stud-welder-axial-catalogue","stud-welder-axial-flow"];
if(Bun.argv.includes("--with-stud-replay")) layers.push("stud-welder-axial-replay");
for(const name of layers){
    const imported=await import("./stage-"+name+".mjs");
    assert(Array.isArray(imported.plannedEdits),name+" missing planned edits");
    for(const [path,before,after] of imported.plannedEdits){
        assert(Buffer.byteLength(resolve(path))<=256,path);
        assert.notDeepEqual(before,after,path);
        if(prefix.has(path)) assert.deepEqual(prefix.get(path),before,name+": "+path);
        else first.set(path,before);
        prefix.set(path,after);
    }
}
const plannedEdits=Array.from(prefix,([path,after])=>[path,first.get(path),after]);
for(const [path,before] of plannedEdits){
    const live=await readFile(path,Buffer.isBuffer(before)?undefined:"utf8").catch(error=>{
        if(error.code!=="ENOENT") throw error;
        return null;
    });
    assert.deepEqual(live,before,path+" changed while composing");
}
assert(!Bun.argv.includes("--apply"));
console.log("Stud Welder calibrated schema dry-composed across "+plannedEdits.length+" guarded paths.");
export {plannedEdits};
