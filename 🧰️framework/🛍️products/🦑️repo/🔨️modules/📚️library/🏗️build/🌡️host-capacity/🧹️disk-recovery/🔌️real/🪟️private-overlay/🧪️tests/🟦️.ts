/** 🪟️ The overlay a killed launch leaves behind goes with the next collection: the shared vectors and the Python oracle decide which, a removal holds the lease of the overlay, and the collector's overlay bound calls the rule. */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {collectDeadPrivateOverlaysV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const scratch=mkdtempSync(join(tmpdir(),"overlays-"));
afterAll(()=>rmSync(scratch,{recursive:true,force:true}));

const run=async(row:typeof fixture.cases[number],base:string,dryRun:boolean)=>{
 const held:string[]=[],path=join(base,row.entry);mkdirSync(base,{recursive:true});
 if(row.directory){mkdirSync(join(path,"w"),{recursive:true});writeFileSync(join(path,"w","file"),"x");}else writeFileSync(path,"x");
 const freed=await collectDeadPrivateOverlaysV1(base,{dryRun,size:async()=>1,refuse:async()=>row.open},{owner:()=>row.owned,claim:async(_base,name)=>{if(!row.claimed)return undefined;held.push("take "+name);return()=>held.push("release "+name+" "+existsSync(path));}});
 return{freed,path,held};
};

test("every vector has the verdict of the fixture and of the oracle",async()=>{
 const oracle=spawnSync(process.env.SEMIO_TEST_PYTHON_BINARY??"python3",["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify(fixture),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 expect(JSON.parse(oracle.stdout)).toEqual(fixture.cases.map(row=>row.goes));
 for(const[index,row] of fixture.cases.entries()){
  const done=await run(row,join(scratch,"apply-"+index),false);
  expect({name:row.name,gone:!existsSync(done.path),freed:done.freed}).toEqual({name:row.name,gone:row.goes,freed:row.goes?1:0});
  if(row.goes)expect(done.held).toEqual(["take "+row.entry,"release "+row.entry+" false"]);
 }
});

test("a dry run counts and keeps; an absent directory is nothing",async()=>{
 const done=await run(fixture.cases[0]!,join(scratch,"dry"),true);
 expect([done.freed,existsSync(done.path),done.held]).toEqual([1,true,[]]);
 expect(await collectDeadPrivateOverlaysV1(join(scratch,"absent"),{dryRun:false,size:async()=>1,refuse:async()=>false})).toBe(0);
});

test("the overlay bound of the collector calls the rule",()=>{
 expect(readFileSync(join(import.meta.dir,"..","..","🟦️.ts"),"utf8")).toMatch(/freed\+=await collectDeadPrivateOverlaysV1\(base,\{dryRun,/u);
});
