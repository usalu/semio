import {describe,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import vectors from "./🧫️vectors.json" with {type:"json"};
import {createHeldPutsWarmerV1,heldPutsFindingV1,heldPutsWarmV1,heldPutsPublicationV1,publishHeldPutsV1,type HeldPutsPublicationV1} from "../🟦️.ts";

describe("held puts publication",()=>{
 test("the vectors answer as the independent oracle answers",()=>{
  const oracle=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),import.meta.dir],{encoding:"utf8"});
  expect(oracle.status).toBe(0);
  let before:HeldPutsPublicationV1|undefined;
  const run=vectors.passes.atMs.map(at=>{before=heldPutsPublicationV1(vectors.passes.text,at,before)!;return[before,heldPutsFindingV1(before)];});
  const warm=vectors.warm.map(row=>heldPutsWarmV1(row.input));
  expect(warm).toEqual(vectors.warm.map(row=>row.expected));
  expect({warm,cases:vectors.cases.map(row=>heldPutsPublicationV1(row.text,vectors.nowMs)??null),run}).toEqual(JSON.parse(oracle.stdout));
 });
 test("the warmer records the held files before and two passes after its query",async()=>{
  const root=mkdtempSync(join(tmpdir(),"held-warm-"));
  try{
   const local=join(root,".cache","f"),asked:(readonly string[])[]=[];let now=0;
   mkdirSync(local,{recursive:true});writeFileSync(join(local,"held-puts.json"),vectors.cases[0]!.text);
   const warmer=createHeldPutsWarmerV1({root,availableMegabytes:()=>8000,now:()=>now,run:async(_root,paths)=>{asked.push(paths);now+=5000;return "done";}});
   warmer.pass();await Bun.sleep(5);expect(asked).toEqual([["a","b","c","d","e"]]);
   rmSync(join(local,"held-puts.json"));warmer.pass();
   expect(warmer.pass()).toEqual({runs:1,atMs:0,durationMs:5000,outcome:"done",heldBefore:7,heldAfter:0});
  }finally{rmSync(root,{recursive:true,force:true});}
 });
 test("the publication follows the local file into the store and leaves with it",()=>{
  const root=mkdtempSync(join(tmpdir(),"held-puts-"));
  try{
   const local=join(root,".cache","f"),origin=join(root,"store","v1","origins","m"),published=join(origin,"held-puts.json");
   mkdirSync(local,{recursive:true});mkdirSync(origin,{recursive:true});
   writeFileSync(join(local,"machine.json"),JSON.stringify({originId:"m",storeRoot:join(root,"store")}));
   writeFileSync(join(local,"held-puts.json"),vectors.cases[0]!.text);
   publishHeldPutsV1(root,vectors.nowMs);
   expect(JSON.parse(readFileSync(published,"utf8")).reasons).toEqual({history:7});
   rmSync(join(local,"held-puts.json"));publishHeldPutsV1(root,vectors.nowMs);
   expect(existsSync(published)).toBe(false);
  }finally{rmSync(root,{recursive:true,force:true});}
 });
});
