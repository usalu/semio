/** 🔐️ Contract: the lock of a server directory belongs to a process (pid and start time) and ends with it: a holder that is alive keeps it, one that was killed (SIGKILL, no cleanup) loses it at once, with no failed attempt and no wait, and a pid that another process reuses does not keep it. */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {acquireRemoteCacheLockV1,REMOTE_CACHE_SERVER_LOCK_V1} from "../../🟦️.ts";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const collectorModule=join(import.meta.dir,"..","..","🟦️.ts");

const holder=async(root:string)=>{
 const script=join(root,"holder.ts");
 writeFileSync(script,`import {acquireRemoteCacheLockV1,REMOTE_CACHE_SERVER_LOCK_V1} from ${JSON.stringify(collectorModule)};\nconst lock=await acquireRemoteCacheLockV1(${JSON.stringify(root)},REMOTE_CACHE_SERVER_LOCK_V1);\nconsole.log(lock.held?"held":"mine");\nsetInterval(()=>{},1000);\n`);
 const child=Bun.spawn([process.execPath,script],{stdout:"pipe",stderr:"ignore"}),reader=child.stdout.getReader(),first=await reader.read();
 expect(new TextDecoder().decode(first.value).trim(),"the holder took the lock").toBe("mine");
 return child;
};

test("a live holder keeps the lock, a killed one loses it at once, and a record that names a reused pid does not hold it",async()=>{
 const root=mkdtempSync(join(tmpdir(),"rcache-lock-"));scratch.push(root);
 const child=await holder(root);
 try{
  expect((await acquireRemoteCacheLockV1(root,REMOTE_CACHE_SERVER_LOCK_V1)).held,"a living process owns it").toBe(true);
  child.kill("SIGKILL");await child.exited;
  const started=Date.now(),lock=await acquireRemoteCacheLockV1(root,REMOTE_CACHE_SERVER_LOCK_V1);
  expect(lock.held,"the lock of the killed process was taken at the first attempt").toBe(false);
  expect(Date.now()-started).toBeLessThan(1000);
  expect(Number(readFileSync(join(root,REMOTE_CACHE_SERVER_LOCK_V1),"utf8").split("\n")[0])).toBe(process.pid);
  if(!lock.held)await lock.release();
  writeFileSync(join(root,REMOTE_CACHE_SERVER_LOCK_V1),`${process.pid}\n${Date.now()}\n${Date.now()-86_400_000}\n`);
  const reused=await acquireRemoteCacheLockV1(root,REMOTE_CACHE_SERVER_LOCK_V1);
  expect(reused.held,"our own pid with another start time is another process").toBe(false);
  if(!reused.held)await reused.release();
 }finally{try{child.kill("SIGKILL");}catch{}}
},30000);
