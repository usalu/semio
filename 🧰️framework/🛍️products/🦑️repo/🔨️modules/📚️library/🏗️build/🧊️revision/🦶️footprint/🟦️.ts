import {createHash} from "node:crypto";
import * as nodeFs from "node:fs";
import {join,sep} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🦶️ The declared numbers of a footprint (single source: `./🧬️schema/🔣️.json`, definition `Policy`). */
export const FOOTPRINT_POLICY_V1=Object.freeze({...schema.definitions.Policy.const});
/** 🦶️ The observation kinds of a footprint, as declared. */
export type FootprintKindV1=(typeof schema.definitions.Kind.enum)[number];
/** 🦶️ One observation: kind, workspace-relative path, JSON text of the call options (empty when none) and the fingerprint of the answer. */
export type FootprintRowV1=readonly [kind:FootprintKindV1,path:string,options:string,fingerprint:string];
/** 🦶️ The read half of `node:fs` a footprint is checked with. */
export type FootprintFsV1=Pick<typeof nodeFs,"statSync"|"lstatSync"|"readdirSync"|"realpathSync"|"existsSync">;
/** 🦶️ What a check found: whether every observation still answers the same, how many were checked and the first one that moved. */
export type FootprintVerdictV1=Readonly<{held:boolean;checked:number;moved?:Readonly<{kind:FootprintKindV1;path:string}>}>;
type StatLikeV1=Readonly<{size:number|bigint;mtimeMs:number|bigint;mode:number|bigint;isDirectory():boolean;isFile():boolean;isSymbolicLink():boolean}>;
type EntryLikeV1=string|Readonly<{name:string;isDirectory():boolean;isFile():boolean}>;

/** 🔏️ The fingerprint of a stat answer: a directory keeps only its mode (its listing is observed on its own), any other entry its type, size, whole-millisecond modification time and mode; `undefined` (a stat that tolerates a missing path) is `none`. */
export const statFingerprintV1=(value:StatLikeV1|undefined):string=>value===undefined?"none":value.isDirectory()?"d:"+Number(value.mode):`${value.isFile()?"f":value.isSymbolicLink()?"l":"o"}:${Number(value.size)}:${Math.round(Number(value.mtimeMs))}:${Number(value.mode)}`;

/** 🔏️ The fingerprint of a listing, independent of the order the file system answers in. */
export function listingFingerprintV1(value:readonly EntryLikeV1[]):string{
 const lines=value.map(entry=>typeof entry==="string"?entry:`${entry.name}\0${entry.isDirectory()?"d":entry.isFile()?"f":"o"}`).sort();
 return createHash("sha256").update(lines.join("\n")).digest("hex").slice(0,FOOTPRINT_POLICY_V1.fingerprintLength);
}

/** 🔏️ The fingerprint of a real path: inside the workspace root it is the path below it, so a checkout elsewhere answers the same. */
export const realFingerprintV1=(value:string,root:string):string=>value===root?"~":value.startsWith(root+sep)?"~"+value.slice(root.length):value;

/** 🔏️ The fingerprint of a failed observation: a missing path (`ENOENT`, `ENOTDIR`) is a stable answer, any other failure is not comparable. */
export const failureFingerprintV1=(error:unknown):string=>{const code=(error as {code?:string})?.code??"unknown";return code==="ENOENT"||code==="ENOTDIR"?"E:"+code:"X:"+code;};

/** 🦶️ Collects the observations of one plan; an observation made twice keeps its latest answer. */
export function createFootprintV1(){
 const rows=new Map<string,FootprintRowV1>();
 return Object.freeze({
  record(kind:FootprintKindV1,path:string,options:string,fingerprint:string):void{rows.set(kind+"\0"+path+"\0"+options,[kind,path,options,fingerprint]);},
  rows:():readonly FootprintRowV1[]=>[...rows.values()].sort((left,right)=>left[1]<right[1]?-1:left[1]>right[1]?1:left[0]<right[0]?-1:left[0]>right[0]?1:left[2]<right[2]?-1:left[2]>right[2]?1:0),
  size:():number=>rows.size,
 });
}

/** 🔭️ The fingerprint the world answers now for one row. */
export function liveFingerprintV1(fs:FootprintFsV1,root:string,row:FootprintRowV1):string{
 const [kind,path,options]=row,absolute=path===""?root:join(root,path),parsed=options===""?undefined:JSON.parse(options);
 try{
  if(kind==="file"||kind==="stat")return statFingerprintV1((fs.statSync as (path:string,options?:unknown)=>StatLikeV1|undefined)(absolute,parsed));
  if(kind==="lstat")return statFingerprintV1((fs.lstatSync as (path:string,options?:unknown)=>StatLikeV1|undefined)(absolute,parsed));
  if(kind==="exists")return fs.existsSync(absolute)?"1":"0";
  if(kind==="readdir")return listingFingerprintV1((fs.readdirSync as (path:string,options?:unknown)=>readonly EntryLikeV1[])(absolute,parsed));
  return realFingerprintV1(fs.realpathSync(absolute),root);
 }catch(error){return failureFingerprintV1(error);}
}

/** 🛡️ Proves that every observation of a footprint still answers the same: probes in chunks, yields between chunks, stops at the first row that moved and when the signal aborts.
 * @see ./🧪️tests/🟦️.ts */
export async function footprintHoldsV1(input:Readonly<{root:string;rows:readonly FootprintRowV1[];fs?:FootprintFsV1;signal?:AbortSignal;chunk?:number;yield?:()=>Promise<void>}>):Promise<FootprintVerdictV1>{
 const fs=input.fs??nodeFs,chunk=input.chunk??FOOTPRINT_POLICY_V1.chunk,pause=input.yield??(()=>new Promise<void>(resolve=>setImmediate(resolve)));
 let checked=0;
 for(let at=0;at<input.rows.length;at+=chunk){
  input.signal?.throwIfAborted();
  for(const row of input.rows.slice(at,at+chunk)){
   checked++;
   if(liveFingerprintV1(fs,input.root,row)!==row[3])return Object.freeze({held:false,checked,moved:Object.freeze({kind:row[0],path:row[1]})});
  }
  await pause();
 }
 return Object.freeze({held:true,checked});
}

/** 🗣️ The localized sentence of a verdict. */
export function footprintTextV1(verdict:FootprintVerdictV1,language:"en"|"de"):string{
 const text=schema.definitions.Texts.const[language];
 return (verdict.held?text.held:text.moved).replace("{rows}",String(verdict.checked)).replace("{path}",verdict.moved?.path??"").replace("{kind}",verdict.moved?.kind??"");
}
