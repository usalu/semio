import {expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {collectNativeOnceV1,NativeCargoUnsupportedV1,type NativeReclaimRunV1} from "../../🦀️native/🟦️.ts";
import {fleetUnitStorageV1} from "../🟦️.ts";

const done=(lines:readonly string[],reports:readonly string[]=[],code=0):NativeReclaimRunV1=>async request=>{for(const line of lines)request.onOutput(line,()=>{});for(const line of reports)request.onReport(line);return{code};};

test("the single-flight bridge asks the native area for the root with its capacity, the demand and the machine lines",async()=>{
 let asked:readonly string[]=[];
 const result=await collectNativeOnceV1("/cache/u",1000.9,{demandBytes:77.5,run:async request=>{asked=request.args;request.onOutput("bytes=4096",()=>{});request.onOutput('applied={"lanes":2,"incremental":1,"retired":3,"spillBytes":9}',()=>{});return{code:0};}});
 expect(asked).toEqual(["cache","gc","--area=cargo-unit-hashes","--store=/cache/u","--capacity=1000","--bytes","--reclaim=77"]);
 expect(result).toEqual({running:false,applied:{lanes:2,incremental:1,sessions:0,nativeBytes:4096,retired:3}});
});

test("a collector that is already at work answers running, and no demand leaves out the reclaim argument",async()=>{
 let asked:readonly string[]=[];
 const run:NativeReclaimRunV1=async request=>{asked=request.args;request.onOutput("collector at work",()=>{});request.onOutput("running=1",()=>{});return{code:0};};
 expect(await collectNativeOnceV1("/cache/u",5,{run})).toEqual({running:true});
 expect(asked.some(argument=>argument.startsWith("--reclaim"))).toBe(false);
});

test("progress lines of the child reach the progress callback and every other line the writer",async()=>{
 const steps:Array<[number,number]>=[],lines:string[]=[];
 await collectNativeOnceV1("/cache/u",5,{progress:(at,of)=>steps.push([at,of]),write:line=>lines.push(line),run:done(["bytes=0","freed something"],["[script] cache:cargo-unit-hashes:1/3","[script] cache:cargo-unit-hashes:2/3","note"])});
 expect(steps).toEqual([[1,3],[2,3]]);expect(lines).toEqual(["freed something","note"]);
});

test("a cancelled child rethrows as an abort, a failing child and an answer without bytes throw, and an aborted signal never starts the child",async()=>{
 await expect(collectNativeOnceV1("/cache/u",5,{run:done([],[],130)})).rejects.toThrow("cancelled");
 await expect(collectNativeOnceV1("/cache/u",5,{run:done(["bytes=1"],[],2)})).rejects.toThrow("exit code 2");
 await expect(collectNativeOnceV1("/cache/u",5,{run:done(["nothing"])})).rejects.toThrow("no bytes");
 const controller=new AbortController();controller.abort(new Error("stop"));let started=false;
 await expect(collectNativeOnceV1("/cache/u",5,{signal:controller.signal,run:async()=>{started=true;return{code:0};}})).rejects.toThrow("stop");
 expect(started).toBe(false);
});

test("a failing child names its last lines in the error, so the cause of a failed collection survives the caller that prints no progress",async()=>{
 await expect(collectNativeOnceV1("/cache/u",5,{run:done([],["error: unknown option --capacity","usage: repo cache gc"],1)})).rejects.toThrow("exit code 1: error: unknown option --capacity | usage: repo cache gc");
});

const oldProgram=["Internal error: Unknown cache option: --store=/cache/u | Unbekannte Option für cache: --store=/cache/u (reference b3538db9)","repository:command failed with exit code 1",`Run 1: output and log in ${"/x".repeat(150)}`,`Run 1 ended with exit code 1: ${"/y".repeat(150)}`];

test("an installed program that does not know the area is told apart from a failing collection",async()=>{
 await expect(collectNativeOnceV1("/cache/u",5,{run:done([],oldProgram,1)})).rejects.toBeInstanceOf(NativeCargoUnsupportedV1);
 await expect(collectNativeOnceV1("/cache/u",5,{run:done([],["refused: installed drift"],1)})).rejects.not.toBeInstanceOf(NativeCargoUnsupportedV1);
});

for(const dryRun of [true,false]){
 const mode=dryRun?"dry run":"collection";
 const asked=async(old:boolean)=>{
  const store=mkdtempSync(join(tmpdir(),"fleet-units-")),stages:number[]=[];
  try{
   const result=await fleetUnitStorageV1(store,100,{dryRun,stages:async taken=>{stages.push(taken);return taken+11;},estimate:async()=>old?{code:1,stdout:"",stderr:oldProgram.join("\n")}:{code:0,stdout:"bytes=7\n"},reclaim:old?done([],oldProgram,1):done(["bytes=7"])});
   return{result,stages};
  }finally{rmSync(store,{recursive:true,force:true});}
 };
 test(`a unit ${mode} with an old program skips the hash area and still runs the other stages`,async()=>{
  expect(await asked(true)).toEqual({result:{bytes:11,unsupported:true},stages:[0]});
 });
 test(`a unit ${mode} with a new program is supported`,async()=>{
  const{result,stages}=await asked(false);
  expect(result.unsupported).toBe(false);
  expect(stages).toEqual(dryRun?[7]:[]);
 });
}
