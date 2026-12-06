import {lstatSync,readdirSync} from "node:fs";
import {join,resolve,sep} from "node:path";
import policy from "../🔣️.json" with {type:"json"};
import envelope from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📏️path-envelope/🧬️schema/🔣️.json" with {type:"json"};
import {checkoutSnapshotMaterializationPrefixV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🏠️short-base/🟦️.ts";
import snapshot from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧬️schema/🔣️.json" with {type:"json"};

const bound=envelope.definitions.Policy.const.maximumCharacters,protocol=snapshot.definitions.Protocol.const,excluded=new Set<string>([...protocol.excludeEverywhere,...policy.excludedSegments]),closure=new Set<string>(protocol.closureRootEntries);

/** 📏️ One checkout file whose path below the materialization root of the build is near or over the bound the build refuses at; `value` counts UTF-16 units like the materializer. */
export type LimitsPathRowV1=Readonly<{kind:"path";subject:string;value:number;limit:number;basisPoints:number;status:"near"|"over";detail:Readonly<{prefix:string}>}>;

/** 🧭️ What a checkout adds in front of a relative path: the length of the live root and the absolute materialization prefix (`<short base>/c/<longest id>/`), both derived from the checkout snapshot protocol.
 * @see ../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧬️schema/🔣️.json */
export type LimitsPathBudgetV1=Readonly<{rootLength:number;prefix:string}>;

/** 🧭️ The budget of one checkout: its live root and the prefix its snapshots are materialized below. */
export const limitsPathBudgetV1=(root:string,environment:Readonly<Record<string,string|undefined>>=process.env):LimitsPathBudgetV1=>({rootLength:resolve(root).length,prefix:checkoutSnapshotMaterializationPrefixV1(root,environment)});

/** 📐️ The length of a checkout-relative file once it is materialized, or `undefined` for a file the snapshot never copies. */
export function limitsMaterializedLengthV1(budget:LimitsPathBudgetV1,file:string):number|undefined{
 const parts=file.split("/");return !closure.has(parts[0]!)||parts.some(part=>excluded.has(part))?undefined:budget.prefix.length+file.length;
}

/** 🚦️ The row of one file: `over` above the bound below the materialization prefix, `near` once the path below the live checkout root is within the declared margin of the bound, `undefined` below. */
export function limitsPathRowV1(budget:LimitsPathBudgetV1,file:string,limits:typeof policy=policy):LimitsPathRowV1|undefined{
 const value=limitsMaterializedLengthV1(budget,file);
 if(value===undefined||value<=bound&&budget.rootLength+1+file.length+limits.path.marginCharacters<=bound)return undefined;
 return {kind:"path",subject:file,value,limit:bound,basisPoints:Math.round(value*10000/bound),status:value>bound?"over":"near",detail:{prefix:budget.prefix}};
}

/** 🚶️ Walks the named files and folders below a checkout root without following links and returns the rows of every file near or over the bound for the `budget` (default: the budget of `root`; a scratch overlay passes the live checkout), longest first; the walk stops at the declared number of entries. */
export function limitsPathRowsV1(root:string,paths:readonly string[],limits:typeof policy=policy,signal?:AbortSignal,budget:LimitsPathBudgetV1=limitsPathBudgetV1(root)):readonly LimitsPathRowV1[]{
 const base=resolve(root),rows:LimitsPathRowV1[]=[],stack=[...new Set(paths.flatMap(path=>{const full=resolve(base,path);return full===base||full.startsWith(base+sep)?[full.slice(base.length+1).split(sep).join("/")]:[];}))];
 let visited=0;
 while(stack.length&&visited<limits.path.maximumEntries){
  signal?.throwIfAborted();
  const path=stack.pop()!;
  let facts;
  try{facts=lstatSync(join(base,path));}catch{continue;}
  if(facts.isFile()){const row=limitsPathRowV1(budget,path,limits);if(row!==undefined)rows.push(row);continue;}
  if(!facts.isDirectory())continue;
  let entries;
  try{entries=readdirSync(join(base,path),{withFileTypes:true});}catch{continue;}
  for(const entry of entries){
   if(excluded.has(entry.name)||path===""&&!closure.has(entry.name))continue;
   visited++;
   const child=path===""?entry.name:path+"/"+entry.name;
   if(entry.isDirectory())stack.push(child);
   else if(entry.isFile()){const row=limitsPathRowV1(budget,child,limits);if(row!==undefined)rows.push(row);}
  }
 }
 return rows.sort((a,b)=>b.value-a.value||(a.subject<b.subject?-1:a.subject>b.subject?1:0));
}
