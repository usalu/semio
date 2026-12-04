import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {receiveOrOpenScriptProcessInvocationV1,withHandledScriptInvocationSignalV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {runToolSyncV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import {nativeGraphCyclesV1,nativeGraphPreparationV1,nativePreflightV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️preflight/📡️worker/🟦️.ts";
import {graphLawCyclesV1,graphLawEdgesV1,graphLawOutputObservationsV1,narrowOutputsLawV1,preparationLawV1,runGraphLawsV1,type GraphLawExecutorV1,type GraphLawWorldV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️preflight/🔁️graph-laws/🟦️.ts";

const [worker,root,scratch,mode]=process.argv.slice(2) as [string,string,string,string?];
const laws=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️preflight/🔁️graph-laws");
const corpus=join(laws,"🧫️fixtures/🔣️.json"),oracle=join(laws,"🧪️tests/🐍️oracle/🐍️.py");
const fixture=JSON.parse(readFileSync(corpus,"utf8")) as {cases:{id:string;world:GraphLawWorldV1;executor?:Record<string,string[]>}[]};
const independent=runToolSyncV1("python",["-I",oracle,corpus],{cwd:root,encoding:"utf8"});
assert.equal(independent.status,0,independent.stderr);
const reference=JSON.parse(independent.stdout);
process.env.SEMIO_NATIVE_PREFLIGHT_READER=resolve(worker);
process.env.SEMIO_TOOL_REPO=resolve(worker);
await receiveOrOpenScriptProcessInvocationV1(process.env,"preflight:verification",async original=>{
 const reader=nativePreflightV1(root,original);
 assert.ok(reader);
 const paired=process.env.SEMIO_TOOL_REPO;
 process.env.SEMIO_TOOL_REPO=join(scratch,"other");
 assert.equal(nativePreflightV1(root,original),undefined);
 process.env.SEMIO_TOOL_REPO=paired;
 const directory=join(scratch,"unallocated");
 assert.ok((await reader("space",directory))>0);
 if(process.platform!=="win32"){
  const {facts}=await reader("physical",directory);
  const problems=await reader("evaluate",facts);
  assert.ok(problems.some(row=>row.en.includes("missing executable:")&&row.de.includes("Programm fehlt:")));
 }
 let cycles=0,outputFindings=0,preparationFindings=0;
 for(const {id,world,executor} of fixture.cases){
  const edges=graphLawEdgesV1(world),native=await nativeGraphCyclesV1(reader,edges);
  assert.deepEqual(native,graphLawCyclesV1(edges),id);
  assert.deepEqual(native.map(row=>({component:row.component,length:row.edges.length})),reference[id].cycles,id);
  cycles+=native.length;
  if(mode==="laws"||mode==="large-laws"){
   const outputs=await reader("outputs",graphLawOutputObservationsV1(world,original.control.signal));
   assert.deepEqual(outputs,narrowOutputsLawV1(world),id);
   assert.deepEqual([...new Set(outputs.map(row=>`${row.code}|${row.subject}|${row.other??""}`))].sort(),reference[id].outputs,id);
   const observe:GraphLawExecutorV1=async step=>executor?.[step.id]??step.declared;
   const preparation=await nativeGraphPreparationV1(reader,world,observe,original.control.signal);
   assert.deepEqual(preparation,await preparationLawV1(world,observe),id);
   assert.deepEqual(preparation.map(row=>`${row.code}|${row.subject}`).sort(),reference[id].preparation,id);
   outputFindings+=outputs.length;
   preparationFindings+=preparation.length;
  }
 }
 let largeBytes=0,cancelled=false;
 if(mode==="large"){
  const graph={nodes:262144,edges:Array.from({length:320000},(_,at)=>{const from=100000+at%140000;return [from,from+1] as const;})};
  largeBytes=Buffer.byteLength(JSON.stringify(graph));
  assert.ok(largeBytes>4*1024*1024);
  assert.deepEqual(await reader("cycles",graph),[]);
  const stop=new AbortController();
  const pending=withHandledScriptInvocationSignalV1(original,stop.signal,child=>nativePreflightV1(root,child)!("cycles",graph));
  const timer=setTimeout(()=>stop.abort(new Error("preflight test cancellation")),250);
  try{assert.deepEqual(await pending,{status:"cancelled"});cancelled=true;}finally{clearTimeout(timer);}
  assert.deepEqual(await reader("cycles",{nodes:2,edges:[[0,1]]}),[]);
 }
 if(mode==="large-laws"){
  const task={id:"producer:prepare",name:"prepare",manifest:"producer/📋️project.json",positive:[],negative:[],outputs:[{shape:["physical","**","witness.ts"],hidden:false}]};
  const table={text:[task.id,task.name,task.manifest,...task.outputs[0]!.shape],shapes:[[3,4,5]],tasks:[{id:0,name:1,manifest:2,positive:[],negative:[],outputs:[{shape:0,hidden:false}]}]};
  function* paths(){
   for(let index=0;index<100000;index++)yield `physical/workspace/source-closure/dependency/${index}/unrelated-file.rs`;
   yield "physical/new\nline/witness.ts";
  }
  largeBytes=[...paths()].reduce((total,path)=>total+Buffer.byteLength(path)+1,0);
  assert.ok(largeBytes>4*1024*1024);
  const row={law:"outputs",code:"output-parent-of-source",severity:"error",subject:task.id,path:"physical/**/witness.ts",declarations:[{file:task.manifest,key:"targets.prepare.outputs"}]};
  assert.deepEqual(await reader("outputs",{table,sources:paths()}),[row]);
  const stop=new AbortController();
  const pending=withHandledScriptInvocationSignalV1(original,stop.signal,child=>nativePreflightV1(root,child)!("outputs",{table,sources:paths()}));
  const timer=setTimeout(()=>stop.abort(new Error("preflight source stream cancellation")),40);
  try{assert.deepEqual(await pending,{status:"cancelled"});cancelled=true;}finally{clearTimeout(timer);}
  assert.deepEqual(await reader("outputs",{table,sources:["physical/witness.ts"]}),[row]);
 }
 if(mode==="checkout-laws"){
  let outputMilliseconds=0,preparationMilliseconds=0,legacyOutputMilliseconds=0,observedFiles=0,recipes=0,headerBytes=0;
  const report=await runGraphLawsV1(root,{scoped:true,signal:original.control.signal,cycles:edges=>nativeGraphCyclesV1(reader,edges),
   outputs:async(world,signal)=>{
    observedFiles=world.files.length;
    const start=performance.now(),observations=graphLawOutputObservationsV1(world,signal);
    headerBytes=Buffer.byteLength(JSON.stringify({version:1,phase:"outputs",input:observations.table}))+1;
    console.log(JSON.stringify({version:1,headerBytes,observedFiles,shapeCount:observations.table.shapes.length}));
    const native=await reader("outputs",observations);
    outputMilliseconds=performance.now()-start;
    const legacyStart=performance.now();
    assert.deepEqual(native,narrowOutputsLawV1(world,signal));
    legacyOutputMilliseconds=performance.now()-legacyStart;
    return native;
   },preparation:async(world,executor,signal)=>{
    recipes=world.recipes.length;
    const start=performance.now(),native=await nativeGraphPreparationV1(reader,world,executor,signal);
    preparationMilliseconds=performance.now()-start;
    assert.deepEqual(native,await preparationLawV1(world,executor,signal));
    return native;
   }});
  console.log(JSON.stringify({version:1,headerBytes,observedFiles,recipes,outputMilliseconds,preparationMilliseconds,legacyOutputMilliseconds,taskCount:report.tasks,edgeCount:report.edges,findings:report.findings.length,blocking:report.blocking.length}));
 }
 console.log(JSON.stringify({version:1,issuedTransport:true,platform:process.platform,graphCases:fixture.cases.length,cycles,outputFindings,preparationFindings,largeBytes,cancelled}));
});
