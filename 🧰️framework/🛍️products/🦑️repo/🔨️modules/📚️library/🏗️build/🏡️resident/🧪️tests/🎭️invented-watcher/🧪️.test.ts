/** 🎭️ The invented watcher reports what really changed: checked against the difference of two complete walks of the change module. */
import {afterAll,expect,test} from "bun:test";
import {chmodSync,mkdirSync,mkdtempSync,realpathSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {POLICY_V1} from "../../📨️protocol/🎚️policy/🟨️.mjs";
import {createWatchSupervisorV1} from "../../🔭️watch/🟨️.mjs";
import {inventedWatcherV1} from "./🟦️.ts";

const root=realpathSync(mkdtempSync(join(tmpdir(),"invented-")));
afterAll(()=>rmSync(root,{recursive:true,force:true}));

test("every change made before a fence is reported before it, a folder as one row, and nothing excluded",async()=>{
 mkdirSync(join(root,"kept/deep"),{recursive:true});mkdirSync(join(root,"hidden"));writeFileSync(join(root,"kept/deep/a"),"a");writeFileSync(join(root,"kept/b"),"b");
 const rows:string[]=[],lost:string[]=[],supervisor=createWatchSupervisorV1({root,policy:POLICY_V1,filter:{excluded:()=>false},rooted:["hidden"],names:["node_modules"],binary:"invented",backend:"native",fenceDirectory:".fence",instance:"t",spawnProcess:inventedWatcherV1,onBatch:async(batch:readonly(readonly[string,number,string])[])=>{rows.push(...batch.filter(row=>!row[2].startsWith(".fence")).map(row=>row.join(" ")));},onLost:(_scope:string,reason:string)=>{lost.push(reason);}} as never);
 expect(await supervisor.start()).toMatchObject({backend:"fsevents",trust:"exact"});
 const steps:[()=>void,string[]][]=[
  [()=>writeFileSync(join(root,"kept/b"),"changed"),["m 0 kept/b"]],
  [()=>chmodSync(join(root,"kept/b"),0o600),["m 0 kept/b"]],
  [()=>renameSync(join(root,"kept/deep"),join(root,"kept/moved")),["r 1 kept/deep","a 1 kept/moved"]],
  [()=>{writeFileSync(join(root,"hidden/x"),"x");mkdirSync(join(root,"node_modules"));},[]],
  [()=>rmSync(join(root,"kept"),{recursive:true}),["r 1 kept"]],
 ];
 for(const[act,expected]of steps){rows.length=0;act();expect((await supervisor.fence()).ok).toBe(true);expect(rows.sort()).toEqual([...expected].sort());}
 expect(lost).toEqual([]);
 await supervisor.stop();
});
