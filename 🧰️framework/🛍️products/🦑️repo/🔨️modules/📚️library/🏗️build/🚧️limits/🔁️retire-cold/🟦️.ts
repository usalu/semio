import {existsSync,readFileSync,readdirSync,statSync} from "node:fs";
import {dirname,join,relative,sep} from "node:path";
import policy from "../🔣️.json" with {type:"json"};
import {rustAggregatesV1,rustHotTypesV1,rustTokensV1,type RustAggregateV1,type RustTokenV1} from "../🧾️rust-source/🟦️.ts";

/** 🧯️ One type whose `#[derive(Mutations)]` attributes the derive itself would refuse or that would silently drop a hot value: a typed code, the file, the type and the facts a message names. */
export type DeriveFindingV1=Readonly<{code:"retire-cold-missing"|"attribute-missing"|"grouped-conflict"|"exclusive"|"reference-pair"|"enum-only";file:string;item:string;line:number;detail:Readonly<Record<string,string|number>>}>;
/** 📜️ The contract the derive owns and reads with `include_str!`: the setting, the hot-value identifiers and the folders no leaf lives in. */
export type DeriveContractV1=Readonly<{version:1;setting:string;aggregateSource:string;hotValues:readonly string[];excludedSegments:readonly string[];maximumFiles:number}>;

const rules=policy.derive;

/** 📜️ Reads the contract of the derive from the checkout; `undefined` when the derive is not in this tree. */
export function deriveContractV1(root:string):DeriveContractV1|undefined{
 try{const value=JSON.parse(readFileSync(join(root,rules.contract),"utf8")) as DeriveContractV1;return value.version===1&&Array.isArray(value.hotValues)?value:undefined;}catch{return undefined;}
}

/** 🔥️ The leaves under an aggregate's folder that hold a hot value in a type position, by first folder segment (the leaf), with the identifiers found; the aggregate's own file, the contract's excluded folders and generated folders are not looked at. */
export function deriveHotLeavesV1(root:string,file:string,contract:DeriveContractV1,excluded:readonly string[]):ReadonlyMap<string,ReadonlySet<string>>{
 const base=join(root,dirname(file)),skip=new Set([...contract.excludedSegments,...excluded]),hot=new Set(contract.hotValues),found=new Map<string,Set<string>>();
 let seen=0;
 const walk=(directory:string):void=>{
  let entries;try{entries=readdirSync(directory,{withFileTypes:true});}catch{return;}
  for(const entry of entries){
   if(skip.has(entry.name)||seen>contract.maximumFiles)continue;
   const path=join(directory,entry.name);
   if(entry.isDirectory()){walk(path);continue;}
   if(!entry.name.endsWith(".rs")||relative(root,path).split(sep).join("/")===file)continue;
   seen++;
   let source:string;try{if(statSync(path).size>policy.limits.maximumFileBytes)continue;source=readFileSync(path,"utf8");}catch{continue;}
   if(!contract.hotValues.some(name=>source.includes(name)))continue;
   const values=rustHotTypesV1(rustTokensV1(source),hot,policy.derive.typeKeywords);
   if(values.size===0)continue;
   const leaf=relative(base,path).split(sep)[0]!,known=found.get(leaf)??new Set<string>();
   for(const value of values)known.add(value);
   found.set(leaf,known);
  }
 };
 walk(base);
 return found;
}

/** 🔍️ Every refusal the derive would make over the attributes of one aggregate, plus the hot value its leaves own while it names no `retire_cold`, all in one pass over the type: a missing `snapshot`, `diff` or `schema`, `reference` without `reference_diff`, `group` with `grouped`, `grouped` with `retained` or `retire_cold`, a struct, and the plain drop that aborts the process in store ingest. */
export function deriveFindingsV1(root:string,file:string,aggregate:RustAggregateV1,contract:DeriveContractV1|undefined,excluded:readonly string[]=policy.excludedSegments):readonly DeriveFindingV1[]{
 const keys=new Set(aggregate.keys),out:DeriveFindingV1[]=[],base={file,item:aggregate.name,line:aggregate.line};
 if(aggregate.kind!=="enum")return [{...base,code:"enum-only",detail:{kind:aggregate.kind}}];
 const missing=policy.derive.required.filter(key=>!keys.has(key));
 if(missing.length)out.push({...base,code:"attribute-missing",detail:{keys:missing.join(", ")}});
 if(keys.has("reference")!==keys.has("reference_diff"))out.push({...base,code:"reference-pair",detail:{present:keys.has("reference")?"reference":"reference_diff"}});
 if(keys.has("group")&&keys.has("grouped"))out.push({...base,code:"exclusive",detail:{keys:"group, grouped"}});
 const clash=["retained","retire_cold"].filter(key=>keys.has(key));
 if(keys.has("grouped")&&clash.length)out.push({...base,code:"grouped-conflict",detail:{keys:clash.join(", ")}});
 if(!keys.has("grouped")&&!keys.has(contract?.setting??"retire_cold")&&contract!==undefined){
  const leaves=deriveHotLeavesV1(root,file,contract,excluded);
  if(leaves.size)out.push({...base,code:"retire-cold-missing",detail:{setting:contract.setting,leaves:[...leaves.keys()].sort().join(", "),values:[...new Set([...leaves.values()].flatMap(set=>[...set]))].sort().join(", ")}});
 }
 return out;
}

/** 🧭️ The aggregates of one Rust source text (nothing when it names no `Mutations`), in source order. */
export function deriveAggregatesV1(source:string):readonly RustAggregateV1[]{
 if(!source.includes(rules.derive))return [];
 const tokens:readonly RustTokenV1[]=rustTokensV1(source);
 return rustAggregatesV1(tokens,rules.derive,rules.attribute);
}

/** 🔎️ Whether a checkout holds the derive contract file; the check is silent without it. */
export const deriveAvailableV1=(root:string):boolean=>existsSync(join(root,rules.contract));
