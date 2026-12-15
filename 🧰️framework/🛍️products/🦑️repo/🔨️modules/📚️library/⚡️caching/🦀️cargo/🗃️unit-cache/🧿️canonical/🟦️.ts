import {closeSync,copyFileSync,existsSync,mkdirSync,mkdtempSync,openSync,readFileSync,readSync,renameSync,rmSync,rmdirSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {randomBytes} from "node:crypto";
import {basename,dirname,join} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {FLEET_POLICY_V1} from "../🛰️fleet/🪪️identity/🟦️.ts";

/** 🧿️ The authored canonical-output policy: where the record of a key lives, how the crate hash is read from a `.rmeta` and what the wrapper says.
 * @see ./🧬️schema/🔣️.json */
export const UNIT_CANONICAL_POLICY_V1=schema.definitions.Policy.const;
const policy=UNIT_CANONICAL_POLICY_V1,messages=schema.definitions.Messages.const;
const triple=new RegExp(policy.rmeta.triple,"u");

/** 🧿️ Reads the crate hash (SVH) of a `.rmeta` as the 32 hexadecimal digits the compiler prints (`rustc -Zls=root`); `undefined` for any layout it does not know. `read(at,length)` answers the bytes at a position of the file (shorter when the file ends).
 * @see ./🐍️oracle/🐍️.py */
export function rmetaCrateHashV1(read:(at:number,length:number)=>Uint8Array):string|undefined{
 const rule=policy.rmeta,front=read(0,rule.rootAt+rule.rootBytes);
 if(front.length<rule.rootAt+rule.rootBytes||!rule.magic.every((byte,at)=>front[at]===byte))return undefined;
 const root=Number(new DataView(front.buffer,front.byteOffset,front.byteLength).getBigUint64(rule.rootAt,true));
 if(!Number.isSafeInteger(root)||root<front.length)return undefined;
 const lead=read(root,2);
 if(lead.length<2||lead[0]!==rule.tag||lead[1]===0||lead[1]>=0x80)return undefined;
 const body=read(root+2,lead[1]+1+rule.hashBytes);
 if(body.length<lead[1]+1+rule.hashBytes||!triple.test(Buffer.from(body.subarray(0,lead[1])).toString("latin1"))||body[lead[1]]!==rule.marker)return undefined;
 return Buffer.from(body.subarray(lead[1]+1)).reverse().toString("hex");
}

/** 🧿️ The crate hash of a `.rmeta` file: reads its header and the few bytes at its crate root only; `undefined` when the file is not one the layout rules know. Never throws. */
export function fileCrateHashV1(path:string):string|undefined{
 try{
  if(!path.endsWith(".rmeta"))return undefined;
  const descriptor=openSync(path,"r");
  try{return rmetaCrateHashV1((at,length)=>{const bytes=Buffer.alloc(length);return bytes.subarray(0,readSync(descriptor,bytes,0,length,at));});}finally{closeSync(descriptor);}
 }catch{return undefined;}
}

/** 🧿️ The crate hash a unit's outputs carry: that of its `.rmeta`, else what `fallback` answers for the first library among them (the compiler's own answer, for outputs this reader does not know); `undefined` for a unit without a library (a program). */
export function outputsCrateHashV1(outputs:readonly string[],fallback?:(path:string)=>string|undefined):string|undefined{
 for(const path of outputs.filter(path=>path.endsWith(".rmeta"))){const hash=fileCrateHashV1(path);if(hash!==undefined)return hash;}
 const library=outputs.find(path=>/\.(?:rmeta|rlib|dylib|so|dll)$/u.test(path));
 return library===undefined?undefined:fallback?.(library);
}

/** 🧿️ What a machine knows about the canonical output of one key. */
export type CanonicalRecordV1=Readonly<{version:1;svh:string;origin:typeof policy.origins[number];atMs:number}>;

const recordFileV1=(root:string,key:string):string=>join(root,FLEET_POLICY_V1.layout.state,policy.directory,key.slice(0,policy.prefix),key);

/** 🧿️ The record of the canonical output of `key` on this machine, `undefined` when none was written or it is unreadable. */
export function readCanonicalV1(root:string,key:string):CanonicalRecordV1|undefined{
 try{
  const row=JSON.parse(readFileSync(recordFileV1(root,key),"utf8")) as Partial<CanonicalRecordV1>;
  return row.version===policy.version&&typeof row.svh==="string"&&/^[0-9a-f]{32}$/u.test(row.svh)&&(policy.origins as readonly string[]).includes(row.origin??"")&&typeof row.atMs==="number"?row as CanonicalRecordV1:undefined;
 }catch{return undefined;}
}

/** 🧿️ Writes the record of `key`: the first writer wins (`replace` false), `replace` overwrites atomically. `true` when the file now names `svh`. Never throws. */
export function recordCanonicalV1(root:string,key:string,svh:string,origin:CanonicalRecordV1["origin"],replace:boolean,now:number=Date.now()):boolean{
 try{
  const file=recordFileV1(root,key),current=readCanonicalV1(root,key);
  if(current!==undefined&&(!replace||current.svh===svh&&current.origin===origin))return current.svh===svh;
  mkdirSync(dirname(file),{recursive:true});
  const temporary=file+"."+randomBytes(3).toString("hex");
  writeFileSync(temporary,JSON.stringify({version:policy.version as CanonicalRecordV1["version"],svh,origin,atMs:now} satisfies CanonicalRecordV1));renameSync(temporary,file);
  return true;
 }catch{return false;}
}

/** 🧿️ How an output relates to the record of its key: `first` (no record), `same`, or `diverged` (the record names `canonical`). */
export type CanonicalJudgementV1=Readonly<{state:"first"}>|Readonly<{state:"same"|"diverged";canonical:string}>;

/** 🧿️ Judges the crate hash `svh` against the record of `key`. */
export function judgeCanonicalV1(root:string,key:string,svh:string):CanonicalJudgementV1{
 const record=readCanonicalV1(root,key);
 return record===undefined?{state:"first"}:record.svh===svh?{state:"same",canonical:svh}:{state:"diverged",canonical:record.svh};
}

/** 🧿️ A place a canonical output can be adopted from: `adopt` puts its files where the compiler wrote its own and answers the crate hash they carry, `undefined` when it holds none (the compiler's files then stay untouched). */
export type CanonicalSourceV1=Readonly<{origin:"fleet";adopt:()=>Promise<string|undefined>}>;

/** 🧿️ What became of an output the compiler produced. */
export type ConvergenceV1=Readonly<{action:"kept"|"adopted"|"replaced";svh:string;previous?:string}>;

/** 🧿️ Settles a unit that was just compiled (here or offloaded) on the one canonical output of its key, before anything is keyed against it: the sources are asked in order (the fleet, which keeps the first writer for every machine) and the first canonical output found is adopted and recorded; without one the record is kept when it agrees, written when there is none and replaced when it names another crate hash that nobody can deliver (the compiled output is then the canonical one from now on). `kept` means the compiler's own files stay.
 * @see ./🧪️tests/🟦️.ts */
export async function convergeV1(input:Readonly<{root:string;key:string;produced:string;sources:readonly CanonicalSourceV1[]}>):Promise<ConvergenceV1>{
 const record=readCanonicalV1(input.root,input.key);
 for(const source of input.sources){
  const adopted=await source.adopt();
  if(adopted!==undefined){recordCanonicalV1(input.root,input.key,adopted,source.origin,true);return adopted===input.produced?{action:"kept",svh:adopted}:{action:"adopted",svh:adopted,previous:input.produced};}
 }
 if(record===undefined||record.svh===input.produced){recordCanonicalV1(input.root,input.key,input.produced,"compiled",false);return{action:"kept",svh:input.produced};}
 recordCanonicalV1(input.root,input.key,input.produced,"compiled",true);
 return{action:"replaced",svh:input.produced,previous:record.svh};
}

/** 🗣️ The bilingual line for one convergence event: `kind` is `adopted`, `replaced`, `refused` or `moved` (see the Messages of the schema). */
export function canonicalTextV1(kind:keyof typeof messages.en,values:Readonly<Record<string,string>>,language:"en"|"de"):string{
 return messages[language][kind].replace(/\{(\w+)\}/gu,(_,name:string)=>values[name]??"");
}

/** ⚛️ Puts a copy of `source` at `destination` through a temporary sibling renamed over it, so a reader of the announced output never finds it absent or half written (the temporary carries the process and a random suffix, so two writers never delete each other's file). */
export function replaceFileV1(source:string,destination:string):void{
 const temporary=destination+"."+process.pid+"-"+randomBytes(4).toString("hex")+".replace.tmp";
 try{copyFileSync(source,temporary);renameSync(temporary,destination);}finally{rmSync(temporary,{force:true});}
}

/** 🧿️ Keeps copies of `paths` so an adoption that fails half way can put the compiler's own files back: `restore` writes them back, `discard` drops the copies. Copies live in a fresh directory of the system's temporary folder. */
export function stashFilesV1(paths:readonly string[]):Readonly<{restore:()=>void;discard:()=>void}>{
 const directory=mkdtempSync(join(tmpdir(),"semio-canonical-")),kept=paths.filter(path=>existsSync(path)).map((path,at)=>{const copy=join(directory,String(at)+"-"+basename(path));copyFileSync(path,copy);return[path,copy] as const;});
 return Object.freeze({restore:()=>{for(const [path,copy] of kept)replaceFileV1(copy,path);},discard:()=>{for(const [,copy] of kept)rmSync(copy,{force:true});try{rmdirSync(directory);}catch{void 0;}}});
}
