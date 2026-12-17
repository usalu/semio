/** 🏃️ Contract: a warm run records its owner when its directory is born, a run that ends keeps only its report and an ended owner record, and an owner is live only while its own process (by pid and creation time) exists on this host.
 * @see ../🧬️schema/🔣️.json */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {NATIVE_BUILD_DRIVER_POLICY_V1,nativeBuildGenerationV1} from "../../🟦️.ts";
import {endRunV1,readRunOwnerV1,removableRunEntriesV1,runOwnerStateV1,warmRunNameV1,writeRunOwnerV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const temporary=():string=>mkdtempSync(join(tmpdir(),"semio-owner-"));

test("a warm generation records its owner and is named as a warm run",()=>{
 const root=temporary();
 try{
  const generation=nativeBuildGenerationV1("warm",root,{target:join(root,"t"),build:join(root,"b")});
  expect(warmRunNameV1(join(generation.root).split("/").pop()!)).toBe(true);
  expect(readRunOwnerV1(generation.root)).toMatchObject({version:1,pid:process.pid});
  expect(runOwnerStateV1(readRunOwnerV1(generation.root))).toBe("live");
  expect(generation.root.startsWith(join(root,NATIVE_BUILD_DRIVER_POLICY_V1.warmRoot))).toBe(true);
  expect(NATIVE_BUILD_DRIVER_POLICY_V1.warmRunPrefix).toBe(schema.properties.policy.properties.runPattern.const[1]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a fresh generation is no warm run and records no owner",()=>{
 const root=temporary();
 try{
  const generation=nativeBuildGenerationV1("fresh",root,{target:join(root,"t"),build:join(root,"b")});
  expect(readRunOwnerV1(generation.root)).toBeNull();
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("ending a run keeps its report and an ended owner record and removes the rest",()=>{
 const root=temporary();
 try{
  mkdirSync(join(root,"r"));writeFileSync(join(root,"r","report.md"),"report");mkdirSync(join(root,"w","k"),{recursive:true});writeFileSync(join(root,"w","k","component.wasm"),"x");mkdirSync(join(root,"l"));writeFileSync(join(root,"stray.tmp"),"");
  writeRunOwnerV1(root);
  expect(removableRunEntriesV1(root).sort()).toEqual(["l","stray.tmp","w"]);
  expect(endRunV1(root,42)).toBe(true);
  expect(readdirSync(root).sort()).toEqual(["owner.json","r"]);
  expect(existsSync(join(root,"r","report.md"))).toBe(true);
  expect(readRunOwnerV1(root)).toMatchObject({pid:process.pid,endedMs:42});
  expect(runOwnerStateV1(readRunOwnerV1(root))).toBe("settled");
  expect(endRunV1(root,43)).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("ending a directory that has no owner record or does not exist never throws",()=>{
 const root=temporary();
 try{
  mkdirSync(join(root,"w"));
  expect(endRunV1(root,1)).toBe(true);
  expect(readRunOwnerV1(root)).toMatchObject({endedMs:1});
  expect(()=>endRunV1(join(root,"absent"),1)).not.toThrow();
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("an owner is live only on its host, while its process exists and until its run ended",()=>{
 const alive=()=>true,gone=()=>false,owner={version:1,pid:7,startMs:5,host:"here"} as const;
 expect(runOwnerStateV1(owner,"here",alive)).toBe("live");
 expect(runOwnerStateV1(owner,"here",gone)).toBe("settled");
 expect(runOwnerStateV1({...owner,endedMs:9},"here",alive)).toBe("settled");
 expect(runOwnerStateV1(owner,"elsewhere",alive)).toBe("unknown");
 expect(runOwnerStateV1(null,"here",alive)).toBe("unknown");
});

test("the real process table tells this process from a finished one",()=>{
 const root=temporary(),child=spawnSync(process.execPath,["-e",""]);
 try{
  writeRunOwnerV1(root,{pid:child.pid!,startMs:Date.now()-60_000});
  expect(runOwnerStateV1(readRunOwnerV1(root))).toBe("settled");
  writeRunOwnerV1(root);
  expect(runOwnerStateV1(readRunOwnerV1(root))).toBe("live");
  writeFileSync(join(root,"owner.json"),"{");
  expect(readRunOwnerV1(root)).toBeNull();
 }finally{rmSync(root,{recursive:true,force:true});}
});
