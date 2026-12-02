import {lstatSync,readFileSync,readdirSync,type Dirent} from "node:fs";
import {join,resolve} from "node:path";
import {laneIdsV1,lanePathsV1} from "../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts";

/** 🛤️ Finds the newest validated Wasm receipt in its actual owned compiler lane. */
export async function findCurrentLaneWasmV1<R extends {observedAtMs:number},C extends {buildDirectory?:string|null}>(cacheRoot:string,validate:(receipt:R)=>Promise<C|undefined>):Promise<{receipt:R;compiler:C}|undefined>{
 const candidates:{receipt:R;compiler:C}[]=[];
 for(const id of laneIdsV1(cacheRoot)){
  const lane=lanePathsV1(cacheRoot,id).build,ledger=join(lane,"semio-wasm-provenance");
  let entries:Dirent[];
  try{if(!lstatSync(lane).isDirectory()||!lstatSync(ledger).isDirectory())continue;entries=readdirSync(ledger,{withFileTypes:true});}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")continue;throw error;}
  for(const entry of entries){
   if(!entry.isDirectory()||!/^[0-9a-f]{24}$/u.test(entry.name))continue;
   const path=join(ledger,entry.name,"wasm.json");let text:string,receipt:R;
   try{if(!lstatSync(path).isFile())continue;text=readFileSync(path,"utf8");receipt=JSON.parse(text) as R;}catch(error){if(error instanceof SyntaxError||(error as NodeJS.ErrnoException).code==="ENOENT")continue;throw error;}
   const compiler=await validate(receipt);if(!compiler||!compiler.buildDirectory||resolve(compiler.buildDirectory)!==resolve(lane))continue;
   try{if(readFileSync(path,"utf8")!==text)continue;}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")continue;throw error;}
   candidates.push({receipt,compiler});
  }
 }
 candidates.sort((a,b)=>b.receipt.observedAtMs-a.receipt.observedAtMs);return candidates[0];
}
