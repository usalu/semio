import { test, expect } from "bun:test";
import { mkdtempSync, mkdirSync, rmSync } from "node:fs";
import { join } from "node:path";
import { createHash } from "node:crypto";
import cases from "./boot-image-custody-cases-dec13.json" with { type: "json" };
import { observeNativeBootTargetsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🥾️boot/🩹️recovery/📡️observe/🟦️.ts";
import { planNativeBootRecoveryV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🥾️boot/🩹️recovery/📋️plan/🟦️.ts";
test("only managed absent images can be selected", async () => {
 const root=mkdtempSync(join(import.meta.dir,"🗑️generated/boot-image-custody-"));
 try {
  for(const row of cases.cases) if(row.kind==="directory") mkdirSync(join(root,row.path),{recursive:true});
  const roster=cases.cases.map(row=>({imagePath:join(root,row.path),mounts:[join(root,"mount",row.name)],owners:true}));
  const observation=await observeNativeBootTargetsV1({bootSession:"12345678-1234-1234-1234-123456789ABC",bootEpochMs:1},[{kind:"images",scope:"images",workspace:join(root,"workspace"),roots:[join(root,"scratch")],now:()=>2000000,roster:async()=>roster,lease:async()=>"unavailable"}]);
  const plan=planNativeBootRecoveryV1(observation);
  for(const row of cases.cases){const hash=createHash("sha256").update(join(root,row.path)).digest("hex");expect(plan.steps.some(step=>step.action==="detach-image"&&step.target===hash),row.name).toBe(row.detach);}
 } finally { rmSync(root,{recursive:true,force:true}); }
});
