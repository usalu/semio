import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";

const {plannedEdits:base}=await import("./compose-power-trowel-float-archive.mjs");
const prefix=new Map(base.map(([path,,after])=>[path,after]));
const first=new Map(base.map(([path,before])=>[path,before]));
globalThis.studWelderPrefix=prefix;
globalThis.powerTrowelPrefix=prefix;

const layers=[
    "power-trowel-vibration-evidence","power-trowel-float-replay","power-trowel-float-replay-law",
    "power-trowel-float-presentation","power-trowel-float-preview","power-trowel-float-text-test",
];
if(Bun.argv.includes("--with-stud-editor")) layers.unshift(
    "stud-welder-axial-presentation","stud-welder-axial-editor","stud-welder-axial-interaction",
    "stud-welder-axial-editor-preview","stud-welder-axial-mounted-law","stud-welder-axial-text-test",
);
if(Bun.argv.includes("--with-trowel-editor")) layers.push("power-trowel-float-editor","power-trowel-float-editor-law");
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
console.log("Power Trowel typed replay, archive and preview dry-compose across "+plannedEdits.length+" guarded paths.");
export {plannedEdits};
