import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join,resolve } from "node:path";
import { performance } from "node:perf_hooks";

const [old,newer]=process.argv.slice(2).map(resolveDirectory);
function resolveDirectory(path:string){return resolve(path);}
assert.ok(old&&newer);
const captured=new Map<string,(event:{data:unknown})=>Promise<void>>();
const runtime=globalThis as any;
let terminal:{kind:string;message?:string}|undefined;
runtime.postMessage=(data:typeof terminal)=>{if(data?.kind!=="progress")terminal=data;};
for(const [id,directory] of [["R145",old],["R146",newer]] as const){
 await import(join(directory,"edition-worker.js"));
 captured.set(id,runtime.onmessage);
}
const g=join(import.meta.dirname,"🗑️generated");
const median=(values:number[])=>[...values].sort((a,b)=>a-b)[Math.floor(values.length/2)]!;
for(const edition of ["IFC4","IFC2X3"]){
 const input=await readFile(join(g,"ifc-early-worker-browser-inputs",edition+"-bom-crlf.ifc"),"utf8");
 const marker="DATA;";
 assert.equal(input.split(marker).length,2);
 const fixture=input.replace(marker,()=>marker+"/*"+"x".repeat(1_048_576)+"*/\n");
 const source=new Blob([fixture]);
 const times:Record<string,number[]>={R145:[],R146:[]};
 for(let trial=-2;trial<11;trial++) for(const id of trial%2?["R146","R145"]:["R145","R146"]){
  const run=captured.get(id)!;
  const data={kind:"open",edition,source,preview:false,replay:[],...(id==="R145"?{original:source}:{})};
  terminal=undefined;
  const start=performance.now();
  await run({data});
  const elapsed=performance.now()-start;
  assert.equal((terminal as undefined|{kind:string;message?:string})?.kind,"opened",JSON.stringify(terminal));
  if(trial>=0)times[id]!.push(elapsed);
 }
 console.log(JSON.stringify({edition,bytes:source.size,pairedTrials:11,preview:false,r145Median:median(times.R145!),r146Median:median(times.R146!)}));
}

await new Promise<void>(resolve => process.stdout.write("", () => resolve()));
process.exit(0);
