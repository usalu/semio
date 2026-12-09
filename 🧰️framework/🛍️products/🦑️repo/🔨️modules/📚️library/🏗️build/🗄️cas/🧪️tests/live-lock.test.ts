import {expect,test} from "bun:test";
import {mkdtempSync,mkdirSync,readFileSync,renameSync,rmSync,writeFileSync,existsSync} from "node:fs";
import {join} from "node:path";
import {open} from "node:fs/promises";
import {tmpdir} from "node:os";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {collectCasV1} from "../🧹️collector/🟦️.ts";
import {CAS_POLICY_V1} from "../🧬️schema/🟦️.ts";
import {ownProcessIdentityV1} from "../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import fixture from "./live-lock.json" with {type:"json"};
const scratch=()=>mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"cas-owner-law-"));

test("a live owner that beat within the stale bound keeps the lock; a dead owner and a live owner that stopped beating are replaced",async()=>{
 const schema={type:"object",required:["cases"],properties:{cases:{type:"array",minItems:4,items:{type:"object",required:["name","alive","stale","takeover"],properties:{name:{type:"string"},alive:{type:"boolean"},stale:{type:"boolean"},takeover:{type:"boolean"}}}}}};
 expect(new Ajv().validate(schema,fixture)).toBe(true);const db=new Database(":memory:");
 try{for(const row of fixture.cases){const root=scratch(),directory=join(root,"v1"),lock=join(directory,"gc.lock");try{mkdirSync(directory);const now=Date.now(),identity=row.alive?ownProcessIdentityV1():{pid:2147483647,startMs:1};writeFileSync(lock,JSON.stringify({...identity,atMs:row.stale?now-CAS_POLICY_V1.lockStaleMs-1:now}));const observed=await collectCasV1({root,dryRun:true,now:()=>now});const takeover=observed.status!=="locked",oracle=db.query("select (not ?1) or ?2 as takeover").get(Number(row.alive),Number(row.stale)) as {takeover:number};expect(takeover,row.name).toBe(row.takeover);expect(Number(takeover),row.name).toBe(oracle.takeover);if(row.alive&&!row.takeover)expect(existsSync(lock)).toBe(true);}finally{rmSync(root,{recursive:true,force:true});}}}finally{db.close();}
});

test("a competing collector can identify the role after a heartbeat",async()=>{
 const root=scratch(),area=join(root,"area");
 try{
  mkdirSync(area);for(let i=0;i<5;i++)writeFileSync(join(area,String(i)),String(i));
  let observations=0;
  await collectCasV1({root,role:"guard-background",dryRun:true,areas:[{id:"fixture",directory:area}],policy:{...CAS_POLICY_V1,checkEvery:1,progressMs:0},progress:async()=>{
   observations++;
   const attempt=await collectCasV1({root,dryRun:true});
   expect(attempt.lockedBy).toMatchObject({pid:process.pid,role:"guard-background"});
  }});
  expect(observations).toBeGreaterThan(1);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("heartbeat and release preserve a replacement lock",async()=>{
 const root=scratch(),area=join(root,"area"),lock=join(root,"v1","gc.lock"),prior=join(root,"v1","old.lock");
 try{mkdirSync(area);for(let i=0;i<5;i++)writeFileSync(join(area,String(i)),String(i));let replacement="",changed=false;
  await expect(collectCasV1({root,dryRun:true,areas:[{id:"fixture",directory:area}],policy:{...CAS_POLICY_V1,checkEvery:1,progressMs:0},progress:()=>{if(!changed){changed=true;renameSync(lock,prior);replacement=JSON.stringify({...ownProcessIdentityV1(),atMs:11,nonce:"replacement"});writeFileSync(lock,replacement);}}})).rejects.toThrow("cas-collector-lock-custody-lost");
  expect(changed).toBe(true);expect(existsSync(lock)).toBe(true);expect(readFileSync(lock,"utf8")).toBe(replacement);
 }finally{rmSync(root,{recursive:true,force:true});}
});


for(const code of ["EIO","ENOSPC"])test("failed initial publication preserves a replacement lock: "+code,async()=>{
 const root=scratch(),lock=join(root,"v1","gc.lock"),prior=join(root,"v1","old.lock"),replacement=JSON.stringify({...ownProcessIdentityV1(),atMs:11,nonce:"replacement"});
 try{await expect(collectCasV1({root,dryRun:true,openLock:async path=>{const handle=await open(path,"wx");return {writeFile:async()=>{renameSync(lock,prior);writeFileSync(lock,replacement);throw Object.assign(Error("injected "+code),{code});},stat:()=>handle.stat(),close:()=>handle.close()} as never;}})).rejects.toThrow();expect(readFileSync(lock,"utf8")).toBe(replacement);}finally{rmSync(root,{recursive:true,force:true});}
});


test("a dead-owner reaper refuses a record replaced before deletion",async()=>{
 const raw=await Bun.file(new URL("../🧹️collector/🟦️.ts",import.meta.url)).text(),start=raw.indexOf("async function acquire("),end=raw.indexOf("async function readLockHolderV1",start);expect(start).toBeGreaterThan(-1);expect(end).toBeGreaterThan(start);
 const source=new Bun.Transpiler({loader:"ts"}).transformSync(raw.slice(start,end));let reads=0,unlinks=0,current=JSON.stringify({pid:42,startMs:1,atMs:1,nonce:"old"});const replacement=JSON.stringify({pid:43,startMs:2,atMs:2,nonce:"new"});
 const ports={join,mkdir:async()=>{},processIdentityForPidV1:()=>({pid:100,startMs:1}),randomBytes:()=>({toString:()=>"mine"}),fullDisk:()=>false,withoutLock:async()=>{},noBeat:async()=>{},parseProcessIdentityV1:(v:any)=>v,processHolderAliveV1:()=>false,readFile:async()=>{const text=current;if(++reads===1)current=replacement;return text;},lstat:async()=>({dev:1,ino:current===replacement?2:1,mtimeMs:1,size:current.length,isFile:()=>true,isSymbolicLink:()=>false}),unlink:async()=>{unlinks++;current="";}};
 const acquire=Function(...Object.keys(ports),source+";return acquire;")(...Object.values(ports));
 const actual=await acquire("/cache",{lockStaleMs:300000},1_000_000,100,async()=>{throw Object.assign(Error("exists"),{code:"EEXIST"});});
 expect(actual).toBeUndefined();expect(unlinks).toBe(0);expect(current).toBe(replacement);
});

// An atomic compare-and-unlink needs the shared kernel-backed custody boundary; the current file API has a final recheck-to-unlink window.
test.todo("a replacement between the final lock recheck and unlink survives");
