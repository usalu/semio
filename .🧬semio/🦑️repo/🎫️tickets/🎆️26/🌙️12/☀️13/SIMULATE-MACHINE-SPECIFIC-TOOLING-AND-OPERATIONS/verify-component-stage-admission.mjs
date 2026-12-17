
import assert from "node:assert/strict";
import {Database} from "bun:sqlite";
const dir="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages";
const pass="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass";
const stage=await Bun.file(dir+"/🟦️.ts").text(),driver=await Bun.file(pass+"/🟦️.ts").text();
const cases=await Bun.file(import.meta.dir+"/component-stage-admission.json").json();
const guard=driver.match(/const stageWriter = (\[.*\])\.includes\(name\)/);
assert(guard);
const gated=new Set(JSON.parse(guard[1]));
assert(stage.includes("withCompilerWorkspaceSharedWriteV1(store.storage,leaseDirectory,inputs,writer=>withCompilerCapacityConsumptionV1"));
const route=stage.match(/stage\.name==="describe"\|\|stage\.capacity==="cleanup"\?stage:\{\.\.\.stage,run:context=>withIssuedResourceOperationV1\(context\.control,\(\)=>(withCompilerWorkspace\w+V1)/);
assert.equal(route?.[1],"withCompilerWorkspaceStageWriteV1");
assert(driver.includes("const leaveStorage = stageWriter ? enterStageStorage?.() : undefined;"));
assert(driver.includes("nativeBuildStorageFloorV1(stageStorageBytes(),reserveBytes,"));
const sql=new Database(":memory:");
const eligible=sql.query("select case when ?1 = 'rustc' then ?2 >= ?3 else ?2 >= ?4 end as ok");
for(const row of cases.operations){
    const modeled=(gated.has(row.stage)?row.measured:row.reserved)<=row.available;
    const oracle=eligible.get(row.stage,row.available,row.reserved,row.measured);
    assert.equal(modeled,row.eligible,row.stage);
    assert.equal(Boolean(oracle.ok),row.eligible,row.stage);
}
sql.close();
console.log(cases.operations.length+" component stage capacity cases passed the mounted routing and independent SQLite oracle.");
