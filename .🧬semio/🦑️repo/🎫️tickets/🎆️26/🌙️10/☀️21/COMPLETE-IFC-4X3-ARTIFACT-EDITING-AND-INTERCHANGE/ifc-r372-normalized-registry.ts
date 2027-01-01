/** 🧾 Recomputes the frozen registry while normalizing only authenticated R372 source postimages. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile as actualRead} from "node:fs/promises";
import {lstatSync,readFileSync,realpathSync} from "node:fs";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";
import {captureR372Predecessor,readR372Ordinary} from "./ifc-r372-source-cut.ts";
import {planR372Delta} from "./ifc-r372-delta.ts";

const root=import.meta.dirname,generated=resolve(root,"🗑️generated"),journal=resolve(generated,"r372-publication-journal");
const oldHashes=["6b957ae487ac1290820e9196de4cc314bd12aa984762b03809db3bbd42f025cb","46207b1072203606e89483c5ee37be8dc64f97726fb5a39f9c0e2e8923abfe4a"];
const nextHashes=["e1916050135fb9b086eb7ee82885e541e8bf22f325b6db7ac28edc94bd4ec912","cc2c3b53fc3730365b7772db10a3e3add4832b9836a160a66a4fc6f7243004b2"];
const planPin="15cbbf6b1d03435c2c95b4e79c3a1f850b75f782c3e07249925934c30b1e08d6";
const io=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io");
const targets=[resolve(io,"indexed-uv.ts"),resolve(io,"texture-compose.ts")],modules=["ifc-r369-browser-sweep.ts","ifc-r370-browser-sweep.ts","ifc-r372-browser-sweep.ts"].map(f=>resolve(root,f));
const hash=(bytes:string|Uint8Array)=>createHash("sha256").update(bytes).digest("hex");

/** 🔒 Accepts only an exact old or exact new target and always returns its authenticated old bytes. */
export function normalizeR372Target(live:Buffer,before:Buffer,index:number):Buffer{
 assert.ok(index===0||index===1);assert.equal(hash(before),oldHashes[index]);
 const current=hash(live);assert.ok(current===oldHashes[index]||current===nextHashes[index],"Changed target source");
 return before;
}
async function calculate(before:Buffer[],simulation?:{state:string;after:Map<string,string>}):Promise<string>{
 for(let i=0;i<2;i++)assert.equal(hash(before[i]!),oldHashes[i]);
 const key=Symbol.for("semio.r372.normalized-read");
 const globals=globalThis as typeof globalThis&{[key:symbol]?:unknown};
 globals[key]=async(path:string,...args:unknown[])=>{
  const absolute=resolve(String(path)),index=targets.indexOf(absolute);
  if(index>=0){
   let live=await actualRead(absolute);
   if(simulation&&(simulation.state==="after"||simulation.state==="mixed"&&index===0))live=Buffer.from(simulation.after.get(absolute)!);
   if(simulation?.state==="bad-target"&&index===0)live=Buffer.from("changed source");
   return normalizeR372Target(live,before[index]!,index);
  }
  const bytes=await actualRead(path as any,...args as []);
  if(simulation?.state==="unrelated"&&absolute===resolve(root,"ifc-texture-pn.test.ts"))return Buffer.concat([bytes as Buffer,Buffer.from("\n")]);
  return bytes;
 };
 plugin({name:"r372-receipt-normalized-registry",setup(build){
  for(const file of modules)build.onLoad({filter:new RegExp("^"+file.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$")},()=>{
   const source=readFileSync(file,"utf8"),old='import {readFile} from "node:fs/promises";';
   assert.equal(source.split(old).length,2,file);
   return{contents:source.replace(old,'const readFile=(...args)=>globalThis[Symbol.for("semio.r372.normalized-read")](...args);'),loader:"ts",resolveDir:root};
  });
 }});
 try{const module=await import(pathToFileURL(modules[2]!).href);return await module.r372BrowserFingerprint();}
 finally{delete globals[key];}
}

if(import.meta.main){
 const [mode,arg,qualification,registry]=Bun.argv.slice(2);
 if(mode==="--simulate"){
  assert.ok(["before","after","mixed","bad-target","unrelated"].includes(arg??""));
  const base=captureR372Predecessor(readR372Ordinary);assert.ok(base);
  const {updates}=await planR372Delta(base),before=targets.map(path=>Buffer.from(base.get(path)!));
  const result=await calculate(before,{state:arg!,after:updates});
  console.log(JSON.stringify({simulated:arg,registry:result}));
 }else{
  assert.equal(mode,"--verify");assert.match(arg??"",/^[a-f0-9]{64}$/u);assert.match(qualification??"",/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u);assert.match(registry??"",/^[a-f0-9]{64}$/u);
  assert.equal(realpathSync(journal),journal);const saved=(name:string)=>{const path=resolve(journal,name),stat=lstatSync(path);assert.ok(stat.isFile()&&!stat.isSymbolicLink());assert.equal(realpathSync(path),path);return readFileSync(path);};
  const ready=saved("ready.json");assert.equal(hash(ready),arg);
  const meta=JSON.parse(ready.toString("utf8"));assert.equal(meta.planPin,planPin);assert.equal(meta.qualification,qualification);assert.equal(meta.registry,registry);
  assert.equal(hash(JSON.stringify({version:1,scope:"ifc-standalone-pn-and-quarter-turn",files:meta.files},null,2)+"\n"),planPin);
  assert.deepEqual(meta.files.map((row:any)=>resolve(row.file)),targets);
  const before=targets.map((_,i)=>saved(i+"-before"));
  const result=await calculate(before);assert.equal(result,registry);
  console.log(JSON.stringify({normalized:true,registry:result,journalPin:arg,qualification}));
 }
}
