/** 🧭️ Contract: every caller names the lock mode, because the backend refuses a request without one (`Closed physical compiler lock request required`); one caller without a mode stopped the graph service start, the stage sweep and the stage writer.
 * @see ../../🟦️.ts */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,resolve} from "node:path";
import {createPosixPhysicalLockBackendV1,PhysicalLockErrorV1} from "../../🟦️.ts";
import {cacheStageLockHeldV1} from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🪣️stage-sweep/🟦️.ts";

const framework=resolve(import.meta.dir,"../../../../../../");

test("no source calls tryLock without a lock mode",()=>{
 const ran=spawnSync("git",["grep","--untracked","-lE","\\.tryLock\\([[:space:]]*\\)","--","*.ts","*.mjs"],{cwd:framework,encoding:"utf8"});
 expect(ran.status===0||ran.status===1).toBe(true);
 expect(ran.stdout.trim()).toBe("");
},60000);

test("a request without a mode is refused as an invalid request",()=>{
 if(!["darwin","linux"].includes(process.platform))return;
 const directory=mkdtempSync(join(tmpdir(),"physical-callers-")),path=join(directory,"lock"),backend=createPosixPhysicalLockBackendV1();
 try{
  writeFileSync(path,"");backend.retain(path);
  expect(()=>backend.tryLock(undefined as never)).toThrow(PhysicalLockErrorV1);
  expect(()=>backend.tryLock(undefined as never)).toThrow("Closed physical compiler lock request required");
 }finally{backend.close();rmSync(directory,{recursive:true,force:true});}
});

test("a stage lock that nobody holds is free and one a live backend holds is held",()=>{
 if(!["darwin","linux"].includes(process.platform))return;
 const directory=mkdtempSync(join(tmpdir(),"physical-callers-")),path=join(directory,"stage.lock"),holder=createPosixPhysicalLockBackendV1();
 try{
  writeFileSync(path,"");
  expect(cacheStageLockHeldV1(path)).toBe(false);
  holder.retain(path);expect(holder.tryLock("exclusive")).toBe(true);
  expect(cacheStageLockHeldV1(path)).toBe(true);
 }finally{holder.close();rmSync(directory,{recursive:true,force:true});}
});
