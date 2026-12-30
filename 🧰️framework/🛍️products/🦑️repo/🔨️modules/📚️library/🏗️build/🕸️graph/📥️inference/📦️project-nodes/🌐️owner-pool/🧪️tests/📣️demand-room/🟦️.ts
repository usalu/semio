/** 📣️ Contract: while the scheduler wants a machine its pool leaves one remote unit free above what the capacity gate keeps, so it runs fewer children; without demand it runs as before.
 * @see ../../🧮️lifecycle/🟦️.ts (`ownerPoolDemandMegabytesV1`) */
import {expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import fixture from "./🔣️.json" with {type:"json"};
import {OWNER_POOL_POLICY_V1 as P,ownerPoolSizingV1} from "../../🟦️.ts";
import {ownerPoolDemandMegabytesV1} from "../../🧮️lifecycle/🟦️.ts";
import {ownerPoolHostOfV1} from "../../../../../../🌐️remote-execution/🛰️sidecar/🏊️pool/🟦️.ts";
import {demandNamesV1,demandYieldsV1,remoteDemandNamesV1,remoteDemandYieldsV1,writeRemoteDemandV1} from "../../../../../../🌐️remote-execution/🛰️sidecar/⏸️release-yield/🟦️.ts";

test("the room kept for a remote unit is the unit and what the gate keeps beyond the pool's floor",()=>{
 const oracle=Bun.spawnSync(["python3","-I",join(import.meta.dir,"🐍️.py")],{stdin:Buffer.from(JSON.stringify({policy:P,cases:fixture.cases}))});
 const expected=JSON.parse(oracle.stdout.toString()) as number[];
 for(const [at,row] of fixture.cases.entries()){
  expect(ownerPoolDemandMegabytesV1(row),row.name).toBe(row.megabytes);
  expect(expected[at],row.name).toBe(row.megabytes);
 }
});

test("the pool claims the demand beside its own view and sizes itself smaller",()=>{
 const given=fixture.pool,view={host:{totalMegabytes:given.totalMegabytes,availableMegabytes:given.availableMegabytes,cores:given.cores,pressure:"normal",load:null,swapOutMegabytesPerSecond:0},grants:[],waiters:[]} as never;
 const size=(demand:number)=>ownerPoolSizingV1({host:{...ownerPoolHostOfV1(view,0,demand),idleCores:given.cores},children:given.children,childMegabytes:given.childMegabytes}).children;
 expect(size(0)).toBe(given.childrenWithoutDemand);
 expect(size(ownerPoolDemandMegabytesV1(fixture.cases[0]!))).toBe(given.childrenWithDemand);
});

test("a fresh demand of a living agent makes the pool yield",()=>{
 const row={version:1,pid:7,updatedMs:1000,queued:0,pinned:0,declined:3};
 expect(demandYieldsV1(row,"owner-pool",2000,()=>true)).toBe(true);
 expect(demandYieldsV1({...row,declined:0},"owner-pool",2000,()=>true)).toBe(false);
});

test("a demand that names this machine clears the room of a whole operation, any other demand the room of one unit",()=>{
 const row={version:1,pid:7,updatedMs:1000,queued:0,pinned:1,declined:0},alive=()=>true;
 expect(demandNamesV1(row,"owner-pool",2000,alive)).toBe(true);
 expect(demandNamesV1({...row,pinned:0,declined:3},"owner-pool",2000,alive)).toBe(false);
 expect(demandNamesV1(row,"owner-pool",2000,()=>false)).toBe(false);
 expect(demandNamesV1(row,"owner-pool",10_000_000,alive)).toBe(false);
 const given=fixture.pool,named=fixture.cases.at(-1)!,size=(asked:boolean)=>ownerPoolSizingV1({host:{...ownerPoolHostOfV1({host:{totalMegabytes:given.totalMegabytes,availableMegabytes:given.availableMegabytes,cores:given.cores,pressure:"normal",load:null,swapOutMegabytesPerSecond:0},grants:[],waiters:[]} as never,0,ownerPoolDemandMegabytesV1({...named,named:asked})),idleCores:given.cores},children:given.children,childMegabytes:given.childMegabytes}).children;
 expect(size(true)).toBeLessThan(size(false));
});

test("the pool reads from the file of the agent whether it is named",()=>{
 const root=mkdtempSync(join(tmpdir(),"owner-pool-named-"));
 try{
  for(const [demand,yields,names] of [[{queued:0,pinned:1,declined:0},true,true],[{queued:2,pinned:0,declined:1},true,false],[undefined,false,false]] as const){
   writeRemoteDemandV1(root,demand);
   expect(remoteDemandYieldsV1(root,"owner-pool")).toBe(yields);
   expect(remoteDemandNamesV1(root,"owner-pool")).toBe(names);
  }
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a named demand that can not be met in full still clears every child, any other one clears none",()=>{
 const view={host:{totalMegabytes:16384,availableMegabytes:3400,cores:8,pressure:"normal",load:null,swapOutMegabytesPerSecond:0},grants:[],waiters:[]} as never;
 const size=(named:boolean)=>ownerPoolSizingV1({host:{...ownerPoolHostOfV1(view,0,ownerPoolDemandMegabytesV1({...fixture.cases.at(-1)!,named}),named),idleCores:8},children:1,childMegabytes:1300}).children;
 expect(size(true)).toBe(0);
 expect(size(false)).toBeGreaterThan(0);
});
