import {afterAll,expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,rmSync,watch,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {runV1,type ReplicaOptionsV1} from "../🟦️.ts";

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`replica-watch-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const until=async(check:()=>boolean,milliseconds:number=30_000):Promise<boolean>=>{const end=Date.now()+milliseconds;while(Date.now()<end){if(check())return true;await Bun.sleep(20);}return check();};

test("every native watch a daemon run opens is closed when it stops, across repeated stops and starts as in a graceful reload, so no FSEvents stream outlives its run",async()=>{
 const store=temp("store"),worktree=temp("a");
 for(const directory of ["src","docs/deep"]){mkdirSync(join(worktree,directory),{recursive:true});writeFileSync(join(worktree,directory,"file.txt"),directory);}
 const open=new Set<ReturnType<typeof watch>>();
 let opened=0;
 const counting=((...args:Parameters<typeof watch>)=>{const handle=watch(...args),close=handle.close.bind(handle);opened++;open.add(handle);handle.close=()=>{open.delete(handle);close();};return handle;}) as typeof watch;
 const options:ReplicaOptionsV1={worktree,storeRoot:store,originId:"a",groupId:"g1",pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,attestMilliseconds:50,entryDirectory:temp("entry"),watchImpl:counting};
 for(let run=0;run<3;run++){
  const controller=new AbortController(),before=opened,running=runV1(options,controller.signal);
  expect(await until(()=>opened>before&&existsSync(join(worktree,".cache","f","health.json")))).toBe(true);
  expect(open.size).toBeGreaterThan(0);
  controller.abort();await running;
  expect([run,open.size]).toEqual([run,0]);
 }
 expect(opened).toBeGreaterThanOrEqual(3*2);
},120_000);
