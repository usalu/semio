/** 🧠️ Since when a worker is behind the live tree, kept in a small file of the checkout's `.cache` so a restart of the helper process does not start the count again.
 * @see ./🧬️schema/🔣️.json
 * @see ./🧪️vectors.json
 * @see ./🐍️.py */
import {mkdirSync,readFileSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {dirname} from "node:path";
import {machinePathV1} from "../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export const IMPLEMENTATION_BEHIND_POLICY_V1=schema.definitions.Policy.const;
const policy=IMPLEMENTATION_BEHIND_POLICY_V1;

export type ImplementationBehindMemoryV1=Readonly<{read():number|undefined;write(sinceMs:number|undefined):void}>;

const moment=(value:unknown):value is number=>Number.isSafeInteger(value)&&(value as number)>0;

/** 🕰️ Since when a worker that falls behind at `nowMs` is behind: the remembered time when it is a safe integer no later than now, else now. Pure. */
export const implementationBehindSinceV1=(remembered:number|undefined,nowMs:number):number=>moment(remembered)&&remembered<=nowMs?remembered:nowMs;

/** 🔎️ The remembered time of the stored text, `undefined` when it is not exactly a `Behind` record. Pure. */
export function implementationBehindOfV1(text:string):number|undefined{
 if(Buffer.byteLength(text)>policy.maximumBytes)return undefined;
 try{
  const value=JSON.parse(text) as Record<string,unknown>|null;
  return value!==null&&typeof value==="object"&&Object.keys(value).sort().join(",")==="sinceMs,version"&&value.version===1&&moment(value.sinceMs)?value.sinceMs:undefined;
 }catch{return undefined;}
}

/** 💾️ The memory of the checkout at `root`: written atomically by rename, removed by `write(undefined)`; no failure to read or write ever reaches the worker. */
export function implementationBehindMemoryV1(root:string):ImplementationBehindMemoryV1{
 const path=():string=>machinePathV1(root,...policy.file.split("/"));
 return Object.freeze({
  read(){
   try{const file=path();return statSync(file).size>policy.maximumBytes?undefined:implementationBehindOfV1(readFileSync(file,"utf8"));}catch{return undefined;}
  },
  write(sinceMs:number|undefined){
   let stage:string|undefined;
   try{
    const file=path();
    if(sinceMs===undefined){rmSync(file,{force:true});return;}
    mkdirSync(dirname(file),{recursive:true});
    stage=`${file}.${process.pid}.tmp`;
    writeFileSync(stage,JSON.stringify({version:1,sinceMs}));
    renameSync(stage,file);
   }catch{if(stage!==undefined)try{rmSync(stage,{force:true});}catch{}}
  },
 });
}
