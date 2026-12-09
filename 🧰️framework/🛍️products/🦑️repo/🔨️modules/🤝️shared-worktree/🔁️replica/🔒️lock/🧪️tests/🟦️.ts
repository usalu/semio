import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {tmpdir,uptime} from "node:os";
import {join} from "node:path";
import {processIdentityForPidV1} from "../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {readLock} from "../../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

test("every read case of the shared fixture gets the same verdict as in Rust",async()=>{
 const root=mkdtempSync(join(tmpdir(),"replica-lock-"));scratch.push(root);
 const directory=join(root,".cache","f"),file=join(directory,"daemon.lock");
 mkdirSync(join(directory,"boot"),{recursive:true});
 const other=process.ppid,dead=spawnSync("true").pid,boot=Date.now()-Math.round(uptime()*1000);
 const pid=(token:unknown):unknown=>token==="$self"?process.pid:token==="$other"?other:token==="$dead"?dead:token;
 for(const row of fixture.reads){
  rmSync(file,{force:true});rmSync(join(directory,"boot","beat.json"),{force:true});
  if(row.file!==null){
   const body=typeof row.file==="string"?row.file:JSON.stringify({version:1,pid:pid(row.file.pid),startMs:row.file.startMs,originId:"m",bootMs:boot+row.file.bootOffsetMs,hb:row.file.hb});
   writeFileSync(file,body);
   const past=new Date(Date.now()-row.ageMs);utimesSync(file,past,past);
  }
  if(row.beat){const identity=processIdentityForPidV1(other);writeFileSync(join(directory,"boot","beat.json"),JSON.stringify({version:1,pid:identity.pid,startMs:identity.startMs,parent:0,startedMs:1,wallMs:Date.now(),phase:"run",base:"b",source:"worktree",lagMs:0}));}
  const got=await readLock(file),want=row.held===null?undefined:{pid:pid(row.held.pid),stale:row.held.stale};
  expect(got,row.name).toEqual(want as never);
 }
});
