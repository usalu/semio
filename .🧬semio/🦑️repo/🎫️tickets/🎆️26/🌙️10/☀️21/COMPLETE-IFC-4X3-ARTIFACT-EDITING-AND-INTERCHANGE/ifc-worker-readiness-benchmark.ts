/** ⏱️ Measures the built worker's readiness handshake on the local platform adapter. */
import assert from "node:assert/strict";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {Worker} from "node:worker_threads";
import {makeFixture} from "./ifc-earlier-private-label-fixture.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";

const args=process.argv.slice(2);
assert.ok(args.length===4||args.length===5&&args[4]==="--earlier");
const earlier=args[4]==="--earlier";
const file=earlier?new Blob([await makeFixture("IFC4")]):undefined;
const variants=[{label:"baseline",root:args[0]!,pin:args[1]!},{label:"candidate",root:args[2]!,pin:args[3]!}];
for(const {root,pin} of variants)await readPinnedStandaloneIfcSite(resolve(root),pin);

async function readiness(root:string){
 const workerUrl=pathToFileURL(resolve(root,"edition-worker.js")).href,start=performance.now();
 const worker=new Worker(new URL("./ifc-deferred-edition-thread.ts",import.meta.url),{workerData:{workerUrl}});
 let timeout:ReturnType<typeof setTimeout>|undefined;
 try{
  return await new Promise<number>((done,fail)=>{
   timeout=setTimeout(()=>fail(Error("Worker readiness timed out")),10000);
   worker.once("error",fail);
   worker.on("message",reply=>{
    if(reply.kind===(earlier?"opened":"detect-ready"))done(performance.now()-start);
    else if(reply.kind!=="progress")fail(Error("Unexpected worker readiness response: "+String(reply.kind)));
   });
   worker.postMessage(earlier?{kind:"open",edition:"IFC4",source:file,preview:false,replay:[]}:{kind:"detect-ready"});
  });
 }finally{
  if(timeout)clearTimeout(timeout);
  await worker.terminate();
 }
}

const readings=new Map(variants.map(({label})=>[label,[] as number[]]));
for(let round=-1;round<9;round++){
 for(const variant of round%2===0?variants:variants.toReversed()){
  const time=await readiness(variant.root);
  if(round>=0)readings.get(variant.label)!.push(time);
 }
}
for(const [label,samples] of readings){
 const ordered=samples.toSorted((a,b)=>a-b),mid=ordered[4]!;
 console.log(JSON.stringify({variant:label,samples:samples.map(n=>Math.round(n*100)/100),medianMs:Math.round(mid*100)/100}));
}
