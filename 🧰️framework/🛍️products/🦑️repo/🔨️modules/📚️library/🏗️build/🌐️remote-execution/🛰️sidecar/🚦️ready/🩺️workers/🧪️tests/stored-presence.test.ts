import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {storeGateV1} from "../../../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import {hasStoredWorkersAsyncV1} from "../🟦️.ts";
import vectors from "./🔣️stored-presence.json" with {type:"json"};

test("the bounded worker presence probe observes real directories and preserves cancellation",async()=>{
 const scratch=mkdtempSync(join(tmpdir(),"wp-")),python=testPythonV1()??"python3";
 try{
  for(const vector of vectors){
   const store=join(scratch,vector.name),base=join(store,"v1","origins");
   mkdirSync(base,{recursive:true});
   for(const name of vector.directories)mkdirSync(join(base,name));
   for(const name of vector.files)writeFileSync(join(base,name),"{}");
   const independent=spawnSync(python,["-I",join(import.meta.dir,"🐍️stored-presence.py"),store],{encoding:"utf8"});
   expect(independent.status,independent.stderr).toBe(0);
   expect(JSON.parse(independent.stdout),vector.name).toBe(vector.present);
   expect(await storeGateV1.settle(store)).toBe("ok");
   expect(await hasStoredWorkersAsyncV1(store,new AbortController().signal),vector.name).toBe(vector.present);
  }
  const rejected=new AbortController(),reason=Error("presence cancelled");
  rejected.abort(reason);
  await expect(hasStoredWorkersAsyncV1(join(scratch,"empty"),rejected.signal)).rejects.toBe(reason);
  const pending=new AbortController(),probe=hasStoredWorkersAsyncV1(join(scratch,"worker-without-readiness-record"),pending.signal);
  pending.abort(reason);
  await expect(probe).rejects.toBe(reason);
  expect(await hasStoredWorkersAsyncV1(join(scratch,"missing"),new AbortController().signal)).toBe(false);
 }finally{rmSync(scratch,{recursive:true,force:true});}
});
