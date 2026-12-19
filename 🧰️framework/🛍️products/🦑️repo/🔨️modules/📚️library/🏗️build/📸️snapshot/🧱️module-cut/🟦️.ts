import {existsSync,lstatSync,readdirSync,readFileSync,renameSync,writeFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import {cargoCoherenceV1,cargoHeldNoticeV1,type CargoGapV1,type CargoNeedV1} from "../../../⚡️caching/🦀️cargo/🎯️need/🟦️.ts";
import {TranspilerV1} from "../../../../../../../🔨️modules/⚙️runtime/🔬️source/🟦️.ts";
import {optionalModuleSpecifiersV1} from "../../🧮️task-model/🔎️module-references/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const P=schema.definitions.Policy.const,T=schema.definitions.Texts.const;
const SHEBANG=/^#![^\r\n]*/u;
const IMPORT=/(?:\bfrom\s*|\bimport\s*\(\s*|\bimport\s+)["'](\.{1,2}\/[^"']+)["']/gu;

/** 🧱️ One module file of the cut that cannot be used: the file and what is wrong with it. */
export type ModuleCutRowV1=Readonly<{path:string;reason:"moving"|"unresolved"|"inconsistent"|"cargo-member"|"cargo-closure";import?:string}>;

function filesV1(root:string,directory:string,found:string[]):void{
  let entries;try{entries=readdirSync(join(root,directory),{withFileTypes:true});}catch{return;}
  for(const entry of entries){
    const path=directory+"/"+entry.name;
    if(entry.isDirectory()){if(!P.skipped.includes(entry.name))filesV1(root,path,found);continue;}
    if(entry.isFile()&&P.extensions.some(extension=>entry.name.endsWith(extension)))found.push(path);
  }
}

/** 🧱️ The module files of the build library and the graph in a cut, as paths relative to its root. */
export function moduleFilesOfCutV1(snapshotRoot:string):string[]{
  const found:string[]=[];
  for(const directory of P.directories)filesV1(snapshotRoot,directory,found);
  return found;
}

let transpiler:TranspilerV1|undefined;

/** 🔗️ The relative import specifiers of one source text that name a file the module must hold (not optional ones). The imports come from the tokenizer of the runtime (template texts, literal names and comments are not imports); a leading `#!` line is dropped first, as the syntax check does, so an executable module is tokenized too; only a text the tokenizer cannot read (a syntax error, refused elsewhere) falls back to the pattern.
 * @see ./🧪️tests/🟦️.ts */
export function relativeSpecifiersOfSourceV1(text:string):string[]{
  let specs:string[];
  try{transpiler??=new TranspilerV1({loader:"ts"});specs=transpiler.scanImports(text.replace(SHEBANG,"")).map(record=>record.path);}
  catch{specs=[...text.matchAll(IMPORT)].map(hit=>hit[1]!);}
  const optional=optionalModuleSpecifiersV1(text);
  return [...new Set(specs.filter(spec=>/^\.{1,2}\//u.test(spec)&&!optional.has(spec)))];
}

/** 🔗️ The relative import specifiers of one source text whose target `exists` does not know. `exists` receives the target as a slash path relative to the root of the cut.
 * @see ./🧪️tests/🟦️.ts */
export function unresolvedImportsOfSourceV1(path:string,text:string,exists:(target:string)=>boolean):string[]{
  const rows:string[]=[],directory=dirname(path);
  for(const spec of relativeSpecifiersOfSourceV1(text)){
    const target=join(directory,spec).split("\\").join("/");
    if(!exists(target)&&!rows.includes(spec))rows.push(spec);
  }
  return rows;
}

/** 🧠️ What a lane remembers of the module files it already read: per path the identity of the lane's file (size, modification time, inode) and the relative specifiers it imports; a file whose identity is unchanged is not read or tokenized again. */
export type ModuleSpecifierMemoV1=Map<string,readonly [identity:string,specifiers:readonly string[]]>;

/** 📖️ Reads the memo a lane saved; an unreadable or foreign file is an empty memo. */
export function readModuleMemoV1(file:string):ModuleSpecifierMemoV1{
  const memo:ModuleSpecifierMemoV1=new Map();
  try{
    const value=JSON.parse(readFileSync(file,"utf8")) as {version?:unknown;rows?:unknown};
    if(value.version===1&&Array.isArray(value.rows))for(const row of value.rows as unknown[])if(Array.isArray(row)&&typeof row[0]==="string"&&typeof row[1]==="string"&&Array.isArray(row[2])&&row[2].every(spec=>typeof spec==="string"))memo.set(row[0],[row[1],row[2] as string[]]);
  }catch{}
  return memo;
}

/** 💾️ Saves a memo when it differs from what `before` read (an atomic rename, so a reader never sees half a file); whether it wrote. */
export function writeModuleMemoV1(file:string,memo:ModuleSpecifierMemoV1,before:ModuleSpecifierMemoV1):boolean{
  const text=JSON.stringify({version:1,rows:[...memo].map(([path,[identity,specifiers]])=>[path,identity,specifiers])});
  if(text===JSON.stringify({version:1,rows:[...before].map(([path,[identity,specifiers]])=>[path,identity,specifiers])}))return false;
  const temporary=file+"."+process.pid+".tmp";
  try{writeFileSync(temporary,text);renameSync(temporary,file);return true;}catch{return false;}
}

/** 🔗️ The relative imports of the module files of a cut whose target file the cut lacks (a half-written peer edit: the importer arrived, the imported file did not), bounded. With a `memo`, only the files whose identity moved since the memo was made are read and tokenized; the memo is updated and forgets files the cut no longer holds. */
export function unresolvedImportsOfCutV1(snapshotRoot:string,files:readonly string[]=moduleFilesOfCutV1(snapshotRoot),memo?:ModuleSpecifierMemoV1):ModuleCutRowV1[]{
  const rows:ModuleCutRowV1[]=[],seen=new Set<string>();
  for(const file of files){
    let specs:readonly string[];
    if(memo!==undefined)seen.add(file);
    try{
      const identity=memo===undefined?"":(info=>info.size+":"+info.mtimeNs+":"+info.ino)(lstatSync(join(snapshotRoot,file),{bigint:true})),held=memo?.get(file);
      if(held!==undefined&&held[0]===identity)specs=held[1];
      else{specs=relativeSpecifiersOfSourceV1(readFileSync(join(snapshotRoot,file),"utf8"));memo?.set(file,[identity,specs]);}
    }catch{memo?.delete(file);continue;}
    const directory=dirname(file),missing:string[]=[];
    for(const spec of specs){
      const target=join(directory,spec).split("\\").join("/");
      if(!existsSync(resolve(snapshotRoot,target))&&!missing.includes(spec))missing.push(spec);
    }
    for(const spec of missing){rows.push({path:file,reason:"unresolved",import:spec});if(rows.length>=P.maximumRows&&memo===undefined)return rows;}
  }
  if(memo!==undefined)for(const path of memo.keys())if(!seen.has(path))memo.delete(path);
  return rows.slice(0,P.maximumRows);
}

/** 🦀️ The rows a Cargo gap blocks the settle with: a missing member of the workspace, or a closure the command reads that cannot be derived. */
export function cargoRowOfGapV1(gap:CargoGapV1):ModuleCutRowV1{
 return gap.reason==="member"?{path:gap.manifest,reason:"cargo-member",import:gap.detail}:{path:gap.manifest,reason:"cargo-closure",import:gap.detail};
}

const fill=(template:string,values:Readonly<Record<string,string|number>>)=>template.replace(/\{(\w+)\}/gu,(_,name:string)=>String(values[name]));
const reasonText=(row:ModuleCutRowV1,language:"en"|"de")=>fill(T.reasons[row.reason][language],{import:row.import??""});

/** 🧱️ Waits, bounded, until the cut of the build library and the graph is settled: no module of the cut written within the quiet window of the promotion policy (`moduleNewestChangeV1` of the live tree), no relative import the cut lacks and no gap in the Cargo closure the command needs, `cargo` (a TypeScript-only command needs none; a workspace member missing outside that closure is only noticed as held back); every unsettled check asks `reacquire` for a fresh cut. A cut whose modules are still moving after `maximumWaitMilliseconds` is pinned as it is (a consistent cut is the best state under churn; going live would chase every peer edit); a cut still lacking an import or torn is the typed refusal `BUILD_SNAPSHOT_MODULE_UNSETTLED` in English and German naming the file.
 * @see ../../🏛️sealed/📤️promotion/🟦️.ts `moduleNewestChangeV1`
 * @see ./🧪️tests/🟦️.ts */
export async function settleModuleCutV1<R extends Readonly<{liveRoot:string;snapshotRoot:string}>>(input:{
  readonly receipt:R;
  readonly reacquire:()=>Promise<R|undefined>;
  readonly newestChange:(liveRoot:string,files:readonly string[])=>{atMs:number;path:string};
  readonly cargo:CargoNeedV1;
  readonly memo?:ModuleSpecifierMemoV1;
  readonly quietMilliseconds?:number;
  readonly inconsistent?:(receipt:R)=>string|undefined;
  readonly now?:()=>number;
  readonly sleep?:(milliseconds:number)=>Promise<void>;
  readonly say?:(line:string)=>void;
  readonly signal?:AbortSignal;
}):Promise<R>{
  const now=input.now??Date.now,sleep=input.sleep??(milliseconds=>new Promise<void>(accept=>setTimeout(accept,milliseconds))),started=now();
  let receipt=input.receipt,noticed:string|undefined;
  for(;;){
    input.signal?.throwIfAborted();
    const files=moduleFilesOfCutV1(receipt.snapshotRoot),newest=input.newestChange(receipt.liveRoot,files);
    const cargo=cargoCoherenceV1(receipt.snapshotRoot,input.cargo,input.signal),held=cargoHeldNoticeV1(cargo.held);
    if(held!==undefined&&held!==noticed){noticed=held;input.say?.(held);}
    const rows:ModuleCutRowV1[]=[...cargo.blocking.map(cargoRowOfGapV1),...unresolvedImportsOfCutV1(receipt.snapshotRoot,files,input.memo)].slice(0,P.maximumRows);
    if(now()-newest.atMs<(input.quietMilliseconds??P.quietMilliseconds))rows.unshift({path:newest.path,reason:"moving"});
    const torn=input.inconsistent?.(receipt);
    if(torn!==undefined)rows.unshift({path:torn,reason:"inconsistent"});
    if(rows.length===0)return receipt;
    const first=rows[0]!,elapsed=now()-started;
    if(elapsed>=P.maximumWaitMilliseconds&&rows.every(row=>row.reason==="moving")){
      const values={seconds:Math.round(elapsed/1000),path:first.path};
      input.say?.(fill(T.pinned.en,values)+" / "+fill(T.pinned.de,values));
      return receipt;
    }
    if(elapsed>=P.maximumWaitMilliseconds){
      const values={seconds:Math.round(elapsed/1000),path:first.path};
      throw Object.assign(new Error(fill(T.refused.en,{...values,reason:reasonText(first,"en")})+" / "+fill(T.refused.de,{...values,reason:reasonText(first,"de")})),{code:P.code,path:first.path,rows});
    }
    input.say?.(fill(T.waiting.en,{reason:reasonText(first,"en"),path:first.path})+" / "+fill(T.waiting.de,{reason:reasonText(first,"de"),path:first.path}));
    await sleep(P.pauseMilliseconds);
    receipt=(await input.reacquire())??receipt;
  }
}
