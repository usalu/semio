import assert from "node:assert/strict";
import { mkdir,readFile,writeFile } from "node:fs/promises";
import { dirname,resolve } from "node:path";
import { plannedEdits } from "./stage-snapshot-namespace-gc.mjs";

const runner = plannedEdits.find(([path])=>path.includes("🏃️runner"));
assert(runner);
const conversion = 'guard==="snapshot"?"snapshot:owner-managed":guard===undefined?undefined:await cacheSnapshotHolderV1(unit,ports,false)';
const finalCheck = 'row.guard==="snapshot"?"snapshot:owner-managed":row.guard===undefined?undefined:await cacheSnapshotHolderV1(path,ports,false)';
const anchor = "async function observe(base:string";
for(const value of [conversion,finalCheck,anchor]) assert.equal(runner[2].split(value).length,2,value);
runner[2] = runner[2].replace(conversion,"await cacheUnitGuardV1(unit,ports,guard)")
    .replace(finalCheck,"await cacheUnitGuardV1(path,ports,row.guard)")
    .replace(anchor,`/** 🧷️ Keeps recursive collection out of snapshot namespaces whose owners acquire their own leases. */
async function cacheUnitGuardV1(unit:string,ports:CacheRunnerPortsV1,guard:Resolved["guard"]):Promise<string|undefined>{
 if(guard==="snapshot")return "snapshot:owner-managed";
 return guard==="mounts"?cacheSnapshotHolderV1(unit,ports,false):undefined;
}

`+anchor);
new Bun.Transpiler({loader:"ts"}).transformSync(runner[2]);
async function verify(path,before){
    assert(resolve(path).length<=256,path);
    const current=await readFile(path).catch(error=>{
        if(error.code!=="ENOENT") throw error;
        return null;
    });
    if(before===null) assert.equal(current,null,path);
    else assert(current?.equals(Buffer.from(before)),path+" changed. Rebase before writing.");
}
for(const [path,before] of plannedEdits) await verify(path,before);
if(Bun.argv.includes("--mount")){
    for(const [path,before,after] of plannedEdits){
        await verify(path,before);
        if(before===null) await mkdir(dirname(path),{recursive:true});
        await writeFile(path,after,before===null?{flag:"wx"}:undefined);
    }
}
console.log((Bun.argv.includes("--mount")?"Mounted ":"Verified ")+plannedEdits.length+" checkout snapshot GC paths.");
