import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{createHash}from"node:crypto";
import{mkdtemp,mkdir,writeFile,rm}from"node:fs/promises";
import{join}from"node:path";
import{protectPreparedCargoLocksV1}from"../🔒️prepared-locks.ts";
import cases from"./prepared-locks.json" with{type:"json"};

test("held locks stay exact while other locks settle",async()=>{
 const base=await mkdtemp(join(process.env.TMPDIR!,"prepared-lock-"));using db=new Database(":memory:");
 try{await mkdir(join(base,"other"));for(const row of cases){await writeFile(join(base,"Cargo.lock"),row.change?"changed":"held");await writeFile(join(base,"other/Cargo.lock"),"old");const digest=createHash("sha256").update("held").digest("hex"),seen:string[]=[];const settle=protectPreparedCargoLocksV1([{path:"Cargo.lock",sha256:digest}],async input=>{seen.push(...input.files);expect(input.protectedLocks).toEqual(["Cargo.lock"]);await writeFile(join(input.stage,"other/Cargo.lock"),"new");return ["other/Cargo.lock"];},base);let accepted=true;try{await settle({stage:base,files:["Cargo.lock","other/Cargo.lock"],signal:new AbortController().signal});}catch{accepted=false;}const oracle=Boolean((db.query("select not ? as accepted").get(Number(row.change)) as {accepted:number}).accepted);expect(accepted).toBe(row.expected);expect(accepted).toBe(oracle);if(accepted){expect(seen).toContain("Cargo.lock");expect(seen).toContain("other/Cargo.lock");}}}finally{await rm(base,{recursive:true,force:true});}
});

test("scoped settlement keeps full inventory while excluding a held owner",async()=>{
 const base=await mkdtemp(join(process.env.TMPDIR!,"scoped-lock-"));
 try{
  for(const name of ["held","selected","unrelated"]){await mkdir(join(base,name));await writeFile(join(base,name,"Cargo.toml"),"[workspace]\n");await writeFile(join(base,name,"Cargo.lock"),name);}
  const files=["held/Cargo.toml","held/Cargo.lock","selected/Cargo.toml","selected/Cargo.lock","unrelated/Cargo.toml","unrelated/Cargo.lock"],calls:string[]=[],fallbacks:string[]=[],digest=createHash("sha256").update("held").digest("hex");
  const {settleSnapshotCargoLocksV1}=await import("../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔒️lock-settle/🟦️.ts");
  const settle=protectPreparedCargoLocksV1([{path:"held/Cargo.lock",sha256:digest}],input=>settleSnapshotCargoLocksV1({...input,language:"en",memo:false,scope:{manifests:["held/Cargo.toml","selected/Cargo.toml"],workspaceManifest:(_stage,manifest)=>manifest,onFallback:reason=>fallbacks.push(reason)},ensure:async({manifest})=>{calls.push(manifest);return "current";}}),base);
  await settle({stage:base,files,signal:new AbortController().signal});
  expect(fallbacks).toEqual([]);expect(calls).toEqual([join(base,"selected/Cargo.toml")]);
 }finally{await rm(base,{recursive:true,force:true});}
});

test("unscoped production settlement leaves held locks and updates other locks",async()=>{
 const base=await mkdtemp(join(process.env.TMPDIR!,"unscoped-lock-"));
 try{
  for(const name of ["held","other"]){await mkdir(join(base,name));await writeFile(join(base,name,"Cargo.toml"),"[workspace]\n");await writeFile(join(base,name,"Cargo.lock"),name);}
  const files=["held/Cargo.toml","held/Cargo.lock","other/Cargo.toml","other/Cargo.lock"],calls:string[]=[],digest=createHash("sha256").update("held").digest("hex");
  const {settleSnapshotCargoLocksV1}=await import("../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔒️lock-settle/🟦️.ts");
  const settle=protectPreparedCargoLocksV1([{path:"held/Cargo.lock",sha256:digest}],input=>settleSnapshotCargoLocksV1({...input,language:"en",memo:false,ensure:async({manifest})=>{calls.push(manifest);await writeFile(join(base,"other/Cargo.lock"),"updated");return "current";}}));
  const changed=await settle({stage:base,files,signal:new AbortController().signal});
  expect(calls).toEqual([join(base,"other/Cargo.toml")]);expect(changed).toEqual(["other/Cargo.lock"]);
 }finally{await rm(base,{recursive:true,force:true});}
});

test("held lock reports live movement as retryable and staged corruption as hard refusal",async()=>{
 const base=await mkdtemp(join(process.env.TMPDIR!,"lock-drift-")),live=join(base,"live"),stage=join(base,"stage"),digest=createHash("sha256").update("held").digest("hex"),staged=createHash("sha256").update("staged").digest("hex");
 try{await mkdir(live);await mkdir(stage);await writeFile(join(stage,"Cargo.lock"),"staged");for(const value of ["held","moved"]){await writeFile(join(live,"Cargo.lock"),value);const liveHash=createHash("sha256").update(value).digest("hex"),settle=protectPreparedCargoLocksV1([{path:"Cargo.lock",sha256:digest}],async()=>[],live);const error=await settle({stage,files:["Cargo.lock"],signal:new AbortController().signal}).then(()=>null,e=>e);expect(error).toBeInstanceOf(Error);expect(error.name).toBe(value==="moved"?"ConcurrentEditErrorV1":"Error");expect(error.message).toContain(digest);expect(error.message).toContain(staged);expect(error.message).toContain(liveHash);}}finally{await rm(base,{recursive:true,force:true});}
});
