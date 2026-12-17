import {expect,test} from "bun:test";
import {collectNativeOnceV1,type NativeReclaimRunV1} from "../../🦀️native/🟦️.ts";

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
