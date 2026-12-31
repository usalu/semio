import { expect,test } from "bun:test";
import { chmod,mkdir,mkdtemp,rm,writeFile } from "node:fs/promises";
import { join } from "node:path";
import { withCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { withBimCandidatePlannedRuntimeV1 } from "./bim-candidate-planned-runtime.ts";

test("ensures only the candidate, then holds and rechecks its exact planned inputs",async()=>{
 const base=await mkdtemp(join(import.meta.dirname,"🗑️generated","pi-")),workspace=join(base,"w"),provider=join(base,"provider"),signal=new AbortController().signal;
 try{
  await mkdir(workspace);await writeFile(join(workspace,"package.json"),"candidate");
  await withCheckoutSnapshotV1({workspace,state:join(base,"state"),entries:["package.json"],settle:false,omitGeneratedOutputs:true,environment:{...process.env,SEMIO_LAND_CACHE:base}},async held=>{
   const generation="a".repeat(64),binding=join(workspace,"node_modules"),target=join(provider,"node_modules"),events:string[]=[];
   const current={version:1 as const,sha256:"b".repeat(64),scopes:[{scope:".",generation,receiptFingerprint:"ready",bindings:[{sourceDirectory:binding,targetDirectory:target}]}]};
   const inputs={sourceSha256:"c".repeat(64),recipeSha256:"d".repeat(64),plans:[{scope:".",plan:{generation,sources:[{path:workspace,kind:"directory" as const,bytes:Buffer.alloc(0)},{path:join(workspace,"package.json"),kind:"file" as const,bytes:Buffer.from("candidate")}]}}]};
   let active=false,changed=false;
   const control={signal},ownership={scopes:[],observed:()=>({root:workspace,texts:[]}),recheck:async()=>{}};
   const captured={bindings:new Map([[binding,target]]),generations:new Map([[provider,{generation,verify:async()=>({entries:1,files:0,sha256:"e".repeat(64)})}]]),providers:{root:base,maximum:1,acquire:async()=>{throw Error("unused");}},control,ownership,planned:async()=>{events.push("planned");if(!active)throw Error("capture closed");return {current:{...current,sha256:changed?"f".repeat(64):current.sha256},inputs};}};
   const ports={prepare:async()=>{events.push("prepare");},ensure:async(request:any)=>{events.push("ensure");expect(request.workspace).toBe(workspace);},capture:async(_:any,body:any)=>{events.push("capture");active=true;try{return await body(captured);}finally{active=false;}}};
   const request={workspace,source:held.root,digest:held.digest,argv:["run","bim"],commandId:"run",environment:{},capacityEnvironment:{},signal};
   expect(await withBimCandidatePlannedRuntimeV1(request,async issued=>{expect(active).toBe(true);expect(issued.ownership).toBe(ownership);events.push("body");return "done";},ports as any)).toBe("done");
   expect(events).toEqual(["prepare","ensure","capture","planned","body","planned"]);expect(active).toBe(false);
   await expect(withBimCandidatePlannedRuntimeV1(request,async()=>{changed=true;},ports as any)).rejects.toThrow("plan changed");changed=false;
   await expect(withBimCandidatePlannedRuntimeV1(request,async()=>{throw Error("unreachable");},{...ports,prepare:async()=>{throw Error("missing capture");}} as any)).rejects.toThrow("missing capture");
   await chmod(join(held.root,"package.json"),0o644);await writeFile(join(held.root,"package.json"),"changed");await expect(withBimCandidatePlannedRuntimeV1(request,async()=>{},ports as any)).rejects.toThrow();
  });
 }finally{await rm(base,{recursive:true,force:true});}
},30000);
