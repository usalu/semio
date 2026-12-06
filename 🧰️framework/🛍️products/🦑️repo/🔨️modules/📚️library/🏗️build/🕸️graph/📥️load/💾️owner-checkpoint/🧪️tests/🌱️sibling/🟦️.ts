import {expect,test} from "bun:test";
import {mkdir,mkdtemp,rm} from "node:fs/promises";
import {realpathSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {runToolSyncV1} from "../../../../../../../../../../🔨️modules/🏃️process/🧰️tools/🟦️.ts";
import cases from "./🔣️.json";
import {rebaseBetweenRootsV1} from "../../../../../👁️observation/🏚️relocation/🟨️.mjs";
import {openOwnerCheckpointV1,openSiblingOwnerCheckpointsV1} from "../../🟦️.ts";

const digest=(letter:string)=>letter.repeat(64),format=digest("f");
const port=()=>({check:()=>undefined,yieldContinuation:async()=>undefined,publish:(_paths:readonly string[],_plan:unknown,write:()=>void)=>{write();return true;}});
const suffix=(index:number)=>"owner-"+index+"\0"+JSON.stringify([[],[]]);
const entry=(index:number,root:string)=>({
 facts:{project:{name:"owner-"+index,targets:{}},files:[root+"/m-"+index],dependencies:[]},
 rows:[{kind:"exists" as const,path:root+"/m-"+index,fact:true},{kind:"lstat" as const,path:"/",fact:"directory"}],
});

test("rebasing between roots equals the independent Python model on the whole case table",()=>{
 const file=join(realpathSync(tmpdir()),"rebase-oracle-"+process.pid+".json");
 require("node:fs").writeFileSync(file,JSON.stringify(cases));
 try{
  const run=runToolSyncV1("python",["-I",join(import.meta.dir,"🐍️.py"),file],{encoding:"utf8",maxBuffer:1<<24});
  expect(run.status,run.stderr).toBe(0);
  const model=JSON.parse(run.stdout);
  cases.rebase.forEach((row,index)=>{
   const ours=rebaseBetweenRootsV1(row.value,row.former,row.live)??null;
   expect(ours,row.name).toEqual(row.expected);
   expect(model[index],row.name).toEqual(row.expected);
  });
 }finally{require("node:fs").rmSync(file,{force:true});}
});

test("a retry on another snapshot lane takes the owners another lane finished, as they read under its own root, and never writes into the other scope",async()=>{
 const base=await mkdtemp(join(tmpdir(),"owner-checkpoint-sibling-")),selections=join(base,"selections"),former="/lanes/repo-3",live="/lanes/repo-8",other=digest("a"),own=digest("b");
 try{
  await mkdir(join(selections,other),{recursive:true});await mkdir(join(selections,own),{recursive:true});
  const writer=await openOwnerCheckpointV1(join(selections,other,"oc"),other,format,port(),former);
  for(const row of cases.owners)writer.save(suffix(row.index),entry(row.index,former));
  writer.flush(true);
  const sibling=openSiblingOwnerCheckpointsV1(selections,own,format,port(),live);
  for(const row of cases.owners)expect(await sibling.read(suffix(row.index))).toEqual(entry(row.index,live));
  expect(await sibling.read(suffix(99))).toBeUndefined();
  const foreign=openSiblingOwnerCheckpointsV1(selections,own,digest("e"),port(),live);
  expect(await foreign.read(suffix(0))).toBeUndefined();
  const same=openSiblingOwnerCheckpointsV1(selections,other,format,port(),former);
  expect(await same.read(suffix(0))).toBeUndefined();
 }finally{await rm(base,{recursive:true,force:true});}
});

test("a sibling whose root cannot be told apart from the live root is not adopted",async()=>{
 const base=await mkdtemp(join(tmpdir(),"owner-checkpoint-nested-")),selections=join(base,"selections"),other=digest("a"),own=digest("b");
 try{
  await mkdir(join(selections,other),{recursive:true});await mkdir(join(selections,own),{recursive:true});
  const writer=await openOwnerCheckpointV1(join(selections,other,"oc"),other,format,port(),"/lanes/repo-3/inner");
  writer.save(suffix(0),entry(0,"/lanes/repo-3/inner"));writer.flush(true);
  const sibling=openSiblingOwnerCheckpointsV1(selections,own,format,port(),"/lanes/repo-3");
  expect(await sibling.read(suffix(0))).toBeUndefined();
 }finally{await rm(base,{recursive:true,force:true});}
});
