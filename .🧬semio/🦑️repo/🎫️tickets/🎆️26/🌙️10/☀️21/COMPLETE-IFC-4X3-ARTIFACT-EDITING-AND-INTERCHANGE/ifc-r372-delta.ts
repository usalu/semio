/** 🧾 Computes a no-write R372 successor plan against an authenticated R370 cut. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {relative,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";
import {captureR372Predecessor,readR372Ordinary} from "./ifc-r372-source-cut.ts";

const digest=(text:string)=>createHash("sha256").update(text).digest("hex");
const io=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io");
const indexed=resolve(io,"indexed-uv.ts"),compose=resolve(io,"texture-compose.ts"),overlay=resolve(import.meta.dirname,"ifc-texture-quarter-turn-overlay.ts"),pnOverlay=resolve(import.meta.dirname,"ifc-texture-pn-overlay.ts");
const hashes={indexedBefore:"6b957ae487ac1290820e9196de4cc314bd12aa984762b03809db3bbd42f025cb",indexedAfter:"e1916050135fb9b086eb7ee82885e541e8bf22f325b6db7ac28edc94bd4ec912",composeBefore:"46207b1072203606e89483c5ee37be8dc64f97726fb5a39f9c0e2e8923abfe4a",composeAfter:"cc2c3b53fc3730365b7772db10a3e3add4832b9836a160a66a4fc6f7243004b2"};

/** 🧩 Uses only two pinned postimages, with the existing overlay applied to the supplied predecessor. */
export async function planR372Delta(input:ReadonlyMap<string,string>){
 const base=captureR372Predecessor(path=>input.get(path));assert.ok(base,"Complete exact R370 source cut required");
 assert.equal(digest(base.get(indexed)!),hashes.indexedBefore);assert.equal(digest(base.get(compose)!),hashes.composeBefore);
 assert.equal(readFileSync(indexed,"utf8"),base.get(indexed));
 assert.equal(digest(readFileSync(pnOverlay,"utf8")),"d526e7fb808e3d5ed2b0f2ec82546f583dbe64d9f4a87ba04a0c2f244470f97d");
 const {pnSourcePath,pnTextureSource}=await import("./ifc-texture-pn-overlay.ts");
 assert.equal(pnSourcePath,indexed);const indexedAfter=pnTextureSource();
 const source=readFileSync(overlay,"utf8");
 assert.equal(digest(source),"c1c52bd142168b254ce4ec0e07030d9bd0671233c7fe1d85a491b8f40d9be854");
 const prior='import {candidateUpdates} from "./ifc-standalone-r370-portable";';
 assert.equal(source.split(prior).length,2);
 const injected=source.replace(prior,()=>`const candidateUpdates=new Map([[${JSON.stringify(compose)},${JSON.stringify(base.get(compose))}]]);`);
 plugin({name:"r372-authenticated-source-cut",setup(build){build.onLoad({filter:/ifc-texture-quarter-turn-overlay[.]ts$/u},({path})=>path===overlay?{contents:injected,loader:"ts",resolveDir:import.meta.dirname}:undefined);}});
 const module=await import(pathToFileURL(overlay).href);
 assert.equal(module.quarterTurnSourcePath,compose);const composeAfter=module.quarterTurnTextureUpdates.get(compose);
 assert.ok(composeAfter);assert.equal(digest(indexedAfter),hashes.indexedAfter);assert.equal(digest(composeAfter),hashes.composeAfter);
 const updates=new Map([[indexed,indexedAfter],[compose,composeAfter]]);
 const files=[...updates].map(([path,text])=>({file:relative(process.cwd(),path),before:digest(base.get(path)!),after:digest(text),bytes:Buffer.byteLength(text)}));
 return {version:1,scope:"ifc-standalone-pn-and-quarter-turn",files,updates};
}

if(import.meta.main){
 const mode=Bun.argv[2];assert.ok(mode==="--check"||mode==="--simulate"||mode==="--simulate-plan");
 if(mode==="--check"){
  const first=captureR372Predecessor(readR372Ordinary),second=captureR372Predecessor(readR372Ordinary);
  if(!first||!second||JSON.stringify([...first])!==JSON.stringify([...second]))console.log(JSON.stringify({live:false,reason:"complete exact R370 predecessor not installed"}));
  else {const {updates,...receipt}=await planR372Delta(first);assert.deepEqual([...first],[...captureR372Predecessor(readR372Ordinary)!]);console.log(JSON.stringify({live:true,receipt}));}
 }else{
  const {candidateUpdates}=await import("./ifc-standalone-r370-portable.ts");
  const future=new Map(candidateUpdates);future.set(indexed,readR372Ordinary(indexed)!);
  const {updates,...receipt}=await planR372Delta(future);
  if(mode==="--simulate-plan"){const text=JSON.stringify(receipt,null,2)+"\n",file=resolve(import.meta.dirname,"🗑️generated/ifc-r372-successor-plan.json");await Bun.write(file,text);console.log(JSON.stringify({simulated:true,plan:digest(text),file}));}
  else console.log(JSON.stringify({simulated:true,receipt}));
 }
}
