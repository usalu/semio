import {describe,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import vectors from "./🧫️vectors.json" with {type:"json"};
import {remoteCacheDerivedBytesV1,remoteCacheSizedBytesV1,startRemoteCacheSizingV1} from "../🟦️.ts";

describe("remote cache sizing",()=>{
 test("the table of vectors holds",()=>{for(const row of vectors.cases)expect(remoteCacheDerivedBytesV1(row.facts,vectors.policy),row.name).toBe(row.bytes);});
 test("the independent python oracle answers the same table",()=>{
  const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🧫️vectors.json")],{encoding:"utf8"});
  expect(run.status).toBe(0);
  const answer=JSON.parse(run.stdout);
  expect(answer.sizes).toEqual(vectors.cases.map(row=>remoteCacheDerivedBytesV1(row.facts,vectors.policy)));
 });
 test("the size follows the disk: it never exceeds the policy and a missing directory is sized from its nearest parent",()=>{
  const directory=mkdtempSync(join(tmpdir(),"sizing-"));
  try{const bytes=remoteCacheSizedBytesV1(join(directory,"absent","deeper"),0,vectors.policy);expect(bytes).toBeGreaterThanOrEqual(vectors.policy.minimumBytes);expect(bytes).toBeLessThanOrEqual(vectors.policy.maximumBytes);}finally{rmSync(directory,{recursive:true,force:true});}
 });
 test("the keeper never bounds a store that has not read its index: the bound would be derived from bytes it does not know yet",async()=>{
  const directory=mkdtempSync(join(tmpdir(),"sizing-")),seen:number[]=[],stop=new AbortController();let held=0,read!:()=>void;const indexed=new Promise<void>(done=>{read=done;});
  try{
   const keeper=startRemoteCacheSizingV1({store:{usage:()=>({bytes:held,maximumEntryBytes:1024,maximumBytes:777}),retune:bytes=>{seen.push(bytes);},indexed:()=>indexed},directory,policy:vectors.policy,intervalMilliseconds:3600000,signal:stop.signal});
   expect(keeper.tick()).toBe(777);expect(seen).toEqual([]);
   held=vectors.policy.minimumBytes+4096;read();await indexed;await Bun.sleep(0);
   expect(seen.length).toBe(1);expect(seen[0]!).toBeGreaterThanOrEqual(held);
  }finally{stop.abort();rmSync(directory,{recursive:true,force:true});}
 });
 test("the keeper retunes the store at once and again on a tick, and a refused bound never throws",()=>{
  const directory=mkdtempSync(join(tmpdir(),"sizing-")),seen:number[]=[],stop=new AbortController();
  try{
   const keeper=startRemoteCacheSizingV1({store:{usage:()=>({bytes:5,maximumEntryBytes:1024}),retune:bytes=>{seen.push(bytes);}},directory,policy:vectors.policy,intervalMilliseconds:3600000,signal:stop.signal});
   expect(seen.length).toBe(1);keeper.tick();expect(seen.length).toBe(2);
   const refusing=startRemoteCacheSizingV1({store:{usage:()=>({bytes:0,maximumEntryBytes:1024}),retune:()=>{throw Error("refused");}},directory,policy:vectors.policy,intervalMilliseconds:3600000,signal:stop.signal});
   expect(()=>refusing.tick()).not.toThrow();
  }finally{stop.abort();rmSync(directory,{recursive:true,force:true});}
 });
});
