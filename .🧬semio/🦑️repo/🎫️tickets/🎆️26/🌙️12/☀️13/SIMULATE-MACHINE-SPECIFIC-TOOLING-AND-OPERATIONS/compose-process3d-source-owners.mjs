import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";

const prefix=new Map(),first=new Map();
const layers=[
    ["process3dAppManifestPrefix","app-manifest"],
    ["process3dWorkcellRecipePrefix","workcell-recipe"],
    ["process3dToolMetricsPrefix","tool-metrics"],
    ["process3dSqliteCatalogPrefix","sqlite-catalog"],
    ["process3dSqliteSemanticPrefix","sqlite-semantic"],
];
for(const [key,name] of layers){
    globalThis[key]=prefix;
    const {plannedEdits}=await import("./stage-process3d-"+name+"-owner.mjs");
    for(const [path,before,after] of plannedEdits){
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
console.log("Process3D editor, workcell and SQLite source owners dry-compose across "+plannedEdits.length+" guarded paths.");
export {plannedEdits};
