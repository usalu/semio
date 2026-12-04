/** 🧪️ Exercises the actual stage watch against a private, child-only warden directory. */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync} from "node:fs";
import {join} from "node:path";
import {tmpdir} from "node:os";
const posix=process.platform==="win32"?test.skip:test;
posix("an owned warden hold defers stall, then calm and stale states preserve it",async()=>{
 const base=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir();mkdirSync(base,{recursive:true});
 const directory=mkdtempSync(join(base,"ready-warden-"));
 try{
  const child=Bun.spawn([process.execPath,join(import.meta.dir,"🏃️watch-fixture.ts"),directory],{env:{...process.env,SEMIO_HOST_CAPACITY_DIRECTORY:join(directory,"capacity"),SEMIO_MACHINE_STATE_DIRECTORY:join(directory,"machine")},stdout:"pipe",stderr:"pipe"});
  const [out,err,exit]=await Promise.all([new Response(child.stdout).text(),new Response(child.stderr).text(),child.exited]);
  expect(exit,err).toBe(0);const result=JSON.parse(out.trim().split("\n").at(-1)!);
  expect(result.heldAlive).toBe(true);expect(result.calmStalled).toBe(true);expect(result.calmDelayMs).toBeGreaterThanOrEqual(3500);expect(result.calmDelayMs).toBeLessThan(15000);expect(result.staleStalled).toBe(true);expect(result.staleDelayMs).toBeLessThan(15000);console.log(JSON.stringify(result));
 }finally{rmSync(directory,{recursive:true,force:true});}
},60000);
