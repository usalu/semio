import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { Database } from "bun:sqlite";
import { checkFrameWorkerCarrierCensus } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/🏗️builder/🟦️.ts";
import cases from "./wgpu-worker-carrier.cases.json";
const scratch=await mkdtemp(fileURLToPath(new URL("./🗑️generated/carrier-proof-",import.meta.url)));
const db=new Database(":memory:");
const oracle=db.query(`SELECT
  (instr(?1,'credentials: "omit",') > 0 OR instr(?1,'credentials: "omit" }') > 0 OR instr(?1,'credentials: ''omit'' }') > 0)
  AND instr(?1,'?token=') = 0 AS valid`);
try{
  const bundle=join(scratch,"packages","ts");
  const staged=resolve(bundle,"../../🎞️frame-worker/🤖️generated/🟨️.js");
  await mkdir(dirname(staged),{recursive:true});
  for(const row of cases){
    assert.equal(Boolean((oracle.get(row.source) as {valid:number}).valid),row.valid,row.name);
    await writeFile(staged,'const marker="semioWgpuWorkerBootstrap duplicate-boot InteractiveWorkerScheduler";'+row.source);
    if(row.valid)assert.doesNotThrow(()=>checkFrameWorkerCarrierCensus(bundle),row.name);
    else assert.throws(()=>checkFrameWorkerCarrierCensus(bundle),/legacy credential carriers/,row.name);
  }
  console.log("Passed eight production carrier scanner cases against SQLite");
}finally{
  db.close();
  await rm(scratch,{recursive:true});
}
