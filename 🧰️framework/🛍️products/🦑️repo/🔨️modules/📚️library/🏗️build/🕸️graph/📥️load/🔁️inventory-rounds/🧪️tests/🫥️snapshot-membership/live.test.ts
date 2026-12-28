import {expect,spyOn,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdir,mkdtemp,rm,writeFile} from "node:fs/promises";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {writeFileSync} from "node:fs";
import cases from "./live.json";
import {buildGraphMembershipV1,buildGraphSourceFactsHoldV1,buildGraphWitnessedMembersV1} from "../../../../📁️workspace/🟦️.ts";
import {settleInventoryRoundsV1} from "../../🟦️.ts";
import {observedFs} from "../../../../../👁️observation/🟨️.mjs";

for(const row of cases)test("live membership witnesses a "+row.name+" member",async()=>{
 const root=await mkdtemp(join(tmpdir(),"live-membership-")),file=join(root,"member"),db=new Database(":memory:");
 try{
  if(row.kind==="directory")await mkdir(file);else if(row.kind==="file")await writeFile(file,"x");
  const expected=db.query("select ? = 'file' as kept").get(row.kind) as {kept:number};
  expect(Boolean(expected.kept)).toBe(row.kept);
  const result=await buildGraphWitnessedMembersV1(root,["member"]);
  expect(result.kept).toEqual(row.kept?["member"]:[]);
  expect(await buildGraphSourceFactsHoldV1(result.observations)).toBe(true);
  if(!row.kept){await rm(file,{recursive:true,force:true});await writeFile(file,"x");expect(await buildGraphSourceFactsHoldV1(result.observations)).toBe(false);}
 }finally{db.close();await rm(root,{recursive:true,force:true});}
});

test("an unowned missing remembered member converges and its return invalidates the cut",async()=>{
 const root=await mkdtemp(join(tmpdir(),"live-unowned-")),changed=new Set<string>();let attempts=0;
 try{
  const result=await settleInventoryRoundsV1({limits:{repairRounds:4,volatileRounds:3,inventoryRounds:12},orNothing:false,
   attempt:async()=>{attempts++;const remembered=["gone.toml"],checked=changed.size?await buildGraphWitnessedMembersV1(root,remembered):{kept:remembered,observations:[]};return {digest:await buildGraphMembershipV1(root,checked.kept),observations:checked.observations};},
   follow:error=>({membership:(error as {code?:string}).code==="BUILD_MEMBERSHIP_CHANGED",paths:(error as {paths?:string[]}).paths??[]}),
   forget:()=>[],dirty:event=>{for(const path of event.paths)changed.add(path);},
  });
  expect(attempts).toBe(2);expect(result.volatile.paths).toEqual([]);expect(await buildGraphSourceFactsHoldV1(result.value!.observations)).toBe(true);
  await writeFile(join(root,"gone.toml"),"[package]");expect(await buildGraphSourceFactsHoldV1(result.value!.observations)).toBe(false);
 }finally{await rm(root,{recursive:true,force:true});}
});

test("a large membership check can be cancelled between batches",async()=>{
 const root=await mkdtemp(join(tmpdir(),"live-cancel-")),controller=new AbortController();
 const invocation={policy:{version:1 as const,owner:"test",maximumElapsedMilliseconds:0},capabilities:{},control:{signal:controller.signal,remainingMilliseconds:()=>null,publish:()=>{},yieldContinuation:async()=>{}}};
 try{
  const pending=buildGraphWitnessedMembersV1(root,Array.from({length:4096},(_,index)=>`missing-${index}`),invocation);
  setTimeout(()=>controller.abort(),0);
  await expect(pending).rejects.toMatchObject({name:"AbortError"});
 }finally{await rm(root,{recursive:true,force:true});}
});

test("a member returning between the first probe and its witness refuses the read",async()=>{
 const root=await mkdtemp(join(tmpdir(),"live-race-")),file=join(root,"member"),original=observedFs.lstatSync;
 const spy=spyOn(observedFs,"lstatSync").mockImplementation(((path:Parameters<typeof original>[0])=>{writeFileSync(file,"x");return original(path);}) as typeof original);
 try{await expect(buildGraphWitnessedMembersV1(root,["member"])).rejects.toMatchObject({code:"BUILD_MEMBERSHIP_CHANGED",paths:["member"]});}
 finally{spy.mockRestore();await rm(root,{recursive:true,force:true});}
});
