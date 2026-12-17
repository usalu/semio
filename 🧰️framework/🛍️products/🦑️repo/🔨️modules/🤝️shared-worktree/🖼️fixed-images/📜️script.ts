#!/usr/bin/env repo
import { randomBytes } from "node:crypto";
import { realpathSync } from "node:fs";
import { join } from "node:path";
import { scriptCompilerAdmissionControlV1 } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { buildBudgetMs } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/⏱️budget/🟦️.ts";
import { Script, ScriptRouter } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { acquireQueuedResourceLease, checkResourceLeaseControl } from "../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import { runRepoScriptMain } from "../../📚️library/📦️packages/🟦️typescript/🏃️process/🟦️.ts";
import { isMainModuleV1 } from "../../../../../📦️packages/🟦️typescript/⚙️runtime/🏁️main/🟦️.ts";
import { attachFixedImagesV1, fixedImageOwnedV1, fixedImagesV1, fixedImagesNoticesV1 } from "./🟨️.mjs";

/** 🛡️ Repairs one recorded fixed image while holding its exclusive image lease. */
export class RepairScript extends Script {
 async run(segments:string[]):Promise<void>{
  if(segments.length!==1||!/^[a-z0-9]+$/u.test(segments[0]!))throw Error("Exactly one fixed image partition is required");
  const root=realpathSync(this.originalRoot),name=segments[0]!,directory=realpathSync(join(root,".cache","b",name)),leaseDirectory=realpathSync(join(root,".cache","b","l","m","data"));
  const row=fixedImagesV1(root).find(item=>item.name===name);if(!row||realpathSync(join(row.mount,".."))!==directory)throw Error("Recorded fixed image required");
  const control=scriptCompilerAdmissionControlV1(this.invocation,"fixed-image:repair",buildBudgetMs()),resource="native-fixed-image:"+directory;
  const lease=await acquireQueuedResourceLease({directory:leaseDirectory,resource,mode:"exclusive",owner:randomBytes(12).toString("hex"),signal:control.signal,control});
  try{
   checkResourceLeaseControl(control);
   const result=attachFixedImagesV1(root,{platform:process.platform,only:[name],quarantineMarkers:true,say:line=>console.error(line)});
   for(const line of fixedImagesNoticesV1(result))console.error(line);
   checkResourceLeaseControl(control);
   if(result.failed.length||!fixedImageOwnedV1(row))throw Error("Recorded fixed image is not mounted with ownership enabled");
  }finally{lease.release();}
 }
}
const router=new ScriptRouter(import.meta.dirname).register("repair",RepairScript);
if(isMainModuleV1(import.meta.url))await runRepoScriptMain(router,import.meta.url);
