/** 🧪️ A recorded cargo log reads into errors with file, line and code and into built crates; the run asks `cargo carried` with one compiler and hands back a fault without a verdict.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {gateCargoRowV1,gateCargoRunV1} from "../🟦️.ts";
import vectors from "./🧫️fixtures/🔣️.json";

test("the log vector reads into the row, and the Python oracle agrees",()=>{
 const{tail,...row}=gateCargoRowV1(vectors.log,vectors.exitCode,vectors.workspace,vectors.crates);
 expect([row,tail.length>0]).toEqual([vectors.row,true]);
 const ran=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🧫️fixtures","🔣️.json")],{encoding:"utf8"});
 expect([ran.stderr,JSON.parse(ran.stdout)]).toEqual(["",vectors.row]);
});

test("the run is one carried check with one compiler, never on an avoided machine",async()=>{
 let asked:Record<string,any>={};
 const answer=await gateCargoRunV1({root:"/r",environment:{},source:"/s",workspace:"w",packages:["alpha","beta"],libraries:true,seconds:600,avoid:["hub"],signal:new AbortController().signal},async input=>{asked=input;return{kind:"fault",fault:{code:"unavailable",en:"busy",de:"belegt"}};});
 expect(answer).toEqual({kind:"fault",code:"unavailable",detail:"busy"});
 expect([asked.id,asked.target,asked.source,asked.arguments,[...asked.claim],asked.budget]).toEqual(["cargo carried",{kind:"any",capability:"cargo"},"/s",{action:"check",configuration:"prototype",parallelism:"1",packages:"alpha,beta",lib:true,workspace:["w"]},["hub"],{seconds:600,memoryMegabytes:1536}]);
});

