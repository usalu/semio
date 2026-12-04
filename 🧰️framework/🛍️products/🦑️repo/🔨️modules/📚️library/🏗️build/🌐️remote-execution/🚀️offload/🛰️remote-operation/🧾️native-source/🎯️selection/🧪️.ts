import {expect,test} from "bun:test";
import {closeSync,mkdtempSync,openSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {tmpdir} from "node:os";
import {spawnSync} from "node:child_process";
import {requireTestToolV1} from "../../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {selectedNativeSourceWorkerV1} from "./🧵️.ts";
import fixture from "./🧫️.json" with {type:"json"};

test("held manifest worker is responsive, checked, and cancellable",async()=>{
 const dir=mkdtempSync(join(tmpdir(),"source-thread-")),path=join(dir,"manifest"),worker=join(import.meta.dir,"🧪️worker.ts");writeFileSync(path,fixture.input);const manifest=openSync(path,"r");
 const input={root:dir,cwd:dir,file:"ok",manifest,receipt:{} as never};
 try{
  let ticks=0;const timer=setInterval(()=>ticks++,10);const value=await selectedNativeSourceWorkerV1(input,undefined,worker);clearInterval(timer);
  const oracle=spawnSync(requireTestToolV1("python"),["-I","-c","import hashlib,sys;print(hashlib.sha256(open(sys.argv[1],\"rb\").read()).hexdigest())",path],{encoding:"utf8"});expect(oracle.status).toBe(0);expect(value.digest).toBe(oracle.stdout.trim());expect(ticks).toBeGreaterThan(1);
  await expect(selectedNativeSourceWorkerV1(input)).rejects.toThrow();
  await expect(selectedNativeSourceWorkerV1({...input,file:"invalid"},undefined,worker)).rejects.toThrow();
  await expect(selectedNativeSourceWorkerV1({...input,file:"error"},undefined,worker)).rejects.toThrow();
  const controller=new AbortController(),pending=selectedNativeSourceWorkerV1(input,controller.signal,worker);setTimeout(()=>controller.abort(),20);await expect(pending).rejects.toThrow();
 }finally{closeSync(manifest);rmSync(dir,{recursive:true,force:true});}
});
