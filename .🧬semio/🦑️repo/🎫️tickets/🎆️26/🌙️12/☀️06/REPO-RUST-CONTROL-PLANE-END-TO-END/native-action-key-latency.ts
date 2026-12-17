/** 🕰️ Compares the issued Rust action-key channel and the in-process implementation. */
import{createHash}from"node:crypto";
import{resolve}from"node:path";
import{pathToFileURL}from"node:url";

const [candidate,expected]=process.argv.slice(2);
if(!candidate||!expected||!/^[a-f0-9]{64}$/u.test(expected))throw Error("Expected candidate and receipt digest");
const digest=async()=>createHash("sha256").update(new Uint8Array(await Bun.file(candidate).arrayBuffer())).digest("hex");
if(await digest()!==expected)throw Error("Candidate changed");

const repo="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio";
const route="🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
const local=(path:string)=>pathToFileURL(resolve(path)).href;
const[{semioActionKeyV1},{withNativeSemioActionKeysV1},{createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope}]=await Promise.all([
 import(local(repo+"/🟦️.ts")),import(local(repo+"/🔑️action-key/🟦️.ts")),import(local(route)),
]);
const data=await Bun.file(resolve(repo+"/🔑️action-key/🧪️tests/🔣️.json")).json();
const seed=data.cases[1].parts;
const inputs=[256,8192].map(size=>({size,parts:{...seed,files:Array.from({length:size},(_,i)=>[
 "workspace/source/🧪️case-"+String(size-i).padStart(6,"0"),i.toString(16).padStart(64,"0"),
 ])}}));
const med=(samples:number[])=>[...samples].sort((a,b)=>a-b)[Math.floor(samples.length/2)]!;
const report=(time:number)=>Number(time.toFixed(3));
Object.assign(process.env,{SEMIO_ADMITTED_GRAPH_WORKER:"1",SEMIO_ADMITTED_ACTION_KEYS:"1",SEMIO_TOOL_REPO:candidate});
const envelope=createScriptProcessEnvelope({version:1,owner:"qualification:action-key-latency",maximumElapsedMilliseconds:30000},{},Date.now());
const signal=new AbortController().signal;
await withScriptProcessEnvelope(envelope,async original=>{
 const control=createIssuedResourceControlV1(original,"qualification:action-key-latency",25000);
 await withNativeSemioActionKeysV1(process.cwd(),original,control,async key=>{
  const first=inputs[0]!.parts;
  const expectedKey=semioActionKeyV1(first);
  const started=performance.now();
  if(await key(first,signal)!==expectedKey)throw Error("First action key differs");
  console.log(JSON.stringify({first_native_ms:report(performance.now()-started)}));
  for(const {size,parts} of inputs){
   const expectedKey=semioActionKeyV1(parts);
   const measurements:{local:number[];native:number[]}={local:[],native:[]};
   for(let iteration=0;iteration<9;iteration++){
    const methods:("local"|"native")[]=iteration%2===0?["local","native"]:["native","local"];
    for(const method of methods){
     const started=performance.now();
     const found=method==="local"?semioActionKeyV1(parts):await key(parts,signal);
     measurements[method].push(performance.now()-started);
     if(found!==expectedKey)throw Error("Measured action key differs");
    }
   }
   console.log(JSON.stringify({files:size,samples:9,in_process_p50_ms:report(med(measurements.local)),native_channel_p50_ms:report(med(measurements.native))}));
  }
 });
});
if(await digest()!==expected)throw Error("Candidate moved during measurement");
