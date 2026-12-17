import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {createIssuedResourceControlV1,createScriptProcessEnvelope,scriptInvocationEnvironment,withScriptProcessEnvelope} from "@semio-tech/process/routing";
import {CAD_ROOT_COMPLETION_MARKER_V1,SIGNED_ORIGINAL_COMPLETION_MARKER_V1,requireCadRootCompletionCountV1,requireSignedOriginalCompletionCountV1,createCadRootCompletionCounterV1} from "../../🧾️completion/🟦️.ts";
import {captureHubTestOutputV1} from "../🟦️.ts";
import fixture from "./🔣️.json";

test("large diagnostics retain their tail and every stdout completion marker",async()=>{
 const db=new Database(":memory:");
 try{await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:hub-output",maximumElapsedMilliseconds:30000},{},Date.now()),async invocation=>{
  const control=createIssuedResourceControlV1(invocation,"test:hub-output",30000),environment=scriptInvocationEnvironment(invocation,process.env);
  for(const count of [0,1,2,3]){
   const source=`process.stderr.write("x".repeat(${fixture.noiseBytes})+"error\\n".repeat(5000)+${JSON.stringify(fixture.tail)});process.stdout.write("long "+"x".repeat(${fixture.noiseBytes})+${JSON.stringify(CAD_ROOT_COMPLETION_MARKER_V1)}+"\\n");const marker=${JSON.stringify(CAD_ROOT_COMPLETION_MARKER_V1)};let n=${count};function emit(){if(!n--)return process.stdout.write("line\\n".repeat(5000)+"last stdout\\n");process.stdout.write(marker.slice(0,3));setImmediate(()=>{process.stdout.write(marker.slice(3)+"\\r\\n");setImmediate(emit);});}emit();`;
   const output=await captureHubTestOutputV1("node",["-e",source],process.cwd(),control,environment,{maximumBytes:fixture.outputBytes,maximumLines:fixture.outputLines});
   expect(output.stderr).toContain(fixture.tail);expect(output.stdout).toContain("last stdout");expect(Buffer.byteLength(output.stdout)+Buffer.byteLength(output.stderr)).toBeLessThanOrEqual(fixture.outputBytes);expect((output.stdout+output.stderr).split("\n").length).toBeLessThanOrEqual(fixture.outputLines);
   const oracle=db.query("select count(*) as n from json_each(?) where value = ?").get(JSON.stringify(["long "+CAD_ROOT_COMPLETION_MARKER_V1,...Array(count).fill(CAD_ROOT_COMPLETION_MARKER_V1),"last stdout"]),CAD_ROOT_COMPLETION_MARKER_V1) as {n:number};expect(output.completionCount).toBe(oracle.n);
   if(count===1)expect(()=>requireCadRootCompletionCountV1(output.completionCount)).not.toThrow();else expect(()=>requireCadRootCompletionCountV1(output.completionCount)).toThrow();
  }
 });}finally{db.close();}
},30000);

test("completion matching spans arbitrary chunks and refuses embedded or oversized rows",()=>{
 const marker=CAD_ROOT_COMPLETION_MARKER_V1,counter=createCadRootCompletionCounterV1();
 for(const part of ["é\n",marker.slice(0,1),marker.slice(1),"\r","\n",marker+"x".repeat(1200000)+"\n",marker])counter.write(part);
 expect(counter.finish()).toBe(2);
});

test("owned decoding preserves a split UTF-8 sequence before a split marker",async()=>{
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:hub-utf8",maximumElapsedMilliseconds:10000},{},Date.now()),async invocation=>{
  const control=createIssuedResourceControlV1(invocation,"test:hub-utf8",10000),marker=CAD_ROOT_COMPLETION_MARKER_V1,source=`process.stdout.write(Buffer.from([195]));setTimeout(()=>{process.stdout.write(Buffer.from([169,10]));process.stdout.write(${JSON.stringify(marker.slice(0,2))});setTimeout(()=>process.stdout.write(${JSON.stringify(marker.slice(2)+"\n")}),10);},10);`;
  const output=await captureHubTestOutputV1("node",["-e",source],process.cwd(),control,scriptInvocationEnvironment(invocation,process.env),{maximumBytes:fixture.outputBytes,maximumLines:fixture.outputLines});
  expect(output.stdout).toContain("é\n");expect(output.completionCount).toBe(1);
 });
},10000);

test("signed and CAD counters survive tail truncation independently",async()=>{
 const db=new Database(":memory:");
 try{await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:hub-signed-output",maximumElapsedMilliseconds:10000},{},Date.now()),async invocation=>{
  const control=createIssuedResourceControlV1(invocation,"test:hub-signed-output",10000),environment=scriptInvocationEnvironment(invocation,process.env);
  for(const count of [0,1,2]){
   const cad=CAD_ROOT_COMPLETION_MARKER_V1,signed=SIGNED_ORIGINAL_COMPLETION_MARKER_V1;
   const source=`const marker=${JSON.stringify(signed)};process.stdout.write(${JSON.stringify(cad+"\nprefix ")}+marker+${JSON.stringify("\n")}+marker+${JSON.stringify(" suffix\n")});for(let i=0;i<${count};i++)process.stdout.write(marker+${JSON.stringify("\r\n")});process.stdout.write(${JSON.stringify("long diagnostic\n")}.repeat(5000)+${JSON.stringify("last stdout\n")});process.stderr.write(${JSON.stringify("long error\n")}.repeat(5000)+${JSON.stringify("last stderr\n")});`;
   const output=await captureHubTestOutputV1("node",["-e",source],process.cwd(),control,environment,{maximumBytes:fixture.outputBytes,maximumLines:fixture.outputLines});
   const oracle=db.query("select count(*) as n from json_each(?) where value = ?").get(JSON.stringify(["prefix "+signed,signed+" suffix",...Array(count).fill(signed)]),signed) as {n:number};expect(output.completionCount).toBe(1);expect(output.signedCompletionCount).toBe(oracle.n);expect(output.stdout).toContain("last stdout");expect(output.stderr).toContain("last stderr");expect(Buffer.byteLength(output.stdout)+Buffer.byteLength(output.stderr)).toBeLessThanOrEqual(fixture.outputBytes);if(count===1)expect(()=>requireSignedOriginalCompletionCountV1(output.signedCompletionCount)).not.toThrow();else expect(()=>requireSignedOriginalCompletionCountV1(output.signedCompletionCount)).toThrow();
  }
 });}finally{db.close();}
},10000);
