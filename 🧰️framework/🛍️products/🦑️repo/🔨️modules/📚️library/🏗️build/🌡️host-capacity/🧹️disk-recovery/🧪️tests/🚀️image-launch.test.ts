import {expect,test} from "bun:test";
import {imageRecoveryCommandV1,runLedgerCollectorV1} from "../🔌️real/🟦️.ts";
import project from "../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/📋️project.json" with {type:"json"};
import {DISK_RECOVERY_POLICY_V1} from "../🟦️.ts";

test("image recovery launches declared build targets with a clean workspace environment",async()=>{
 for(const action of ["regrow","reclaim"] as const)for(const deferred of [false,true]){
  const target=`cache-${action}-rust`;
  expect(project.targets).toHaveProperty(target);
  const [command,args,env]=await imageRecoveryCommandV1("/live",action,"rust",{SEMIO_REPO_BINARY:"repo",SEMIO_SOURCE_SNAPSHOT_ROOT:"/snapshot",SEMIO_WORKSPACE_ROOT:"/wrong",REPO_ROOT:"/wrong",[DISK_RECOVERY_POLICY_V1.environmentDeferred]:"foreign"},undefined,deferred);
  expect(command).toBe("repo");expect(args).toEqual(["run",`repo-cache-reset:${target}`]);
  expect(env.SEMIO_WORKSPACE_ROOT).toBe("/live");expect(env.REPO_ROOT).toBe("/live");
  expect(env.SEMIO_SOURCE_SNAPSHOT_ROOT).toBeUndefined();expect(env[DISK_RECOVERY_POLICY_V1.environmentChild]).toBe("1");
  const deferredFlag=env[DISK_RECOVERY_POLICY_V1.environmentDeferred];
  if(deferred)expect(deferredFlag).toBe("1");
  else expect(deferredFlag).toBeUndefined();
 }
});

 test("ledger recovery launches cache collection in the workspace",async()=>{
  const {mkdtempSync,writeFileSync,readFileSync,rmSync}=await import("node:fs"),{tmpdir}=await import("node:os"),{join}=await import("node:path"),root=mkdtempSync(join(tmpdir(),"disk-ledger-")),script=join(root,"child.js"),receipt=join(root,"receipt.json");
  try{
   writeFileSync(script,`require("node:fs").writeFileSync(${JSON.stringify(receipt)},JSON.stringify([process.argv.slice(2),process.env.SEMIO_WORKSPACE_ROOT,process.env.REPO_ROOT,process.env[${JSON.stringify(DISK_RECOVERY_POLICY_V1.environmentChild)}],process.env.SEMIO_SOURCE_SNAPSHOT_ROOT??null]));`);
   await runLedgerCollectorV1(root,{...process.env,SEMIO_SOURCE_SNAPSHOT_ROOT:"/old"},undefined,10,"dependencies",{},[process.execPath,script]);
   expect(JSON.parse(readFileSync(receipt,"utf8"))).toEqual([["cache","gc","--area=dependencies","--reclaim=10"],root,root,"1",null]);
  }finally{rmSync(root,{recursive:true,force:true});}
 });


test("ledger launch propagates dry-run and cannot invoke applying collection",async()=>{
 const {mkdtempSync,writeFileSync,readFileSync,existsSync,rmSync}=await import("node:fs"),{tmpdir}=await import("node:os"),{join}=await import("node:path"),root=mkdtempSync(join(tmpdir(),"disk-ledger-dry-")),script=join(root,"child.js"),receipt=join(root,"receipt.json"),sentinel=join(root,"data");
 const fixture=JSON.parse(await Bun.file(join(import.meta.dir,"ledger-dry-run.json")).text()) as {cases:{dryRun:boolean;args:string[];retains:boolean}[]};
 const Ajv=(await import("ajv")).default,validate=new Ajv().compile({type:"object",required:["dryRun","args","retains"],properties:{dryRun:{type:"boolean"},args:{type:"array",items:{type:"string"}},retains:{type:"boolean"}},if:{properties:{dryRun:{const:true}}},then:{properties:{args:{type:"array",contains:{const:"--dry-run"}},retains:{const:true}}},else:{properties:{args:{type:"array",not:{type:"array",contains:{const:"--dry-run"}}},retains:{const:false}}}});
 try{
  writeFileSync(script,`const fs=require("node:fs");const args=process.argv.slice(2);fs.writeFileSync(${JSON.stringify(receipt)},JSON.stringify(args));if(!args.includes("--dry-run"))fs.unlinkSync(${JSON.stringify(sentinel)});`);
  for(const row of fixture.cases){expect(validate(row)).toBe(true);writeFileSync(sentinel,"protected");await runLedgerCollectorV1(root,process.env,undefined,10,"dependencies",{},[process.execPath,script],row.dryRun);expect(JSON.parse(readFileSync(receipt,"utf8"))).toEqual(row.args);expect(existsSync(sentinel)).toBe(row.retains);if(row.retains)rmSync(sentinel);}
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("an owned ledger child finishes without starting another collector",async()=>{
 const {mkdtemp,readFile,rm}=await import("node:fs/promises"),{tmpdir}=await import("node:os"),{join}=await import("node:path");
 const root=await mkdtemp(join(tmpdir(),"ledger-child-"));
 try{
  await runLedgerCollectorV1(root,process.env,undefined,undefined,"dependencies",{},[process.execPath,join(import.meta.dir,"👶️ledger.ts")]);
  expect(JSON.parse(await readFile(join(root,"finished.json"),"utf8"))).toEqual({arguments:["cache","gc","--area=dependencies"],child:"1"});
 }finally{await rm(root,{recursive:true,force:true});}
});
