import {readFileSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const protocol=schema.definitions.Protocol.const;
/** 🚰️ Names the closed protocol of draining an image before it is stretched.
 * @see ./🧬️schema/🔣️.json */
export const NATIVE_IMAGE_DRAIN_V1=protocol;
/** 🚰️ The recorded state of a drain: `draining` since a time (new acquisitions spill into shards) or `cooldown` since a given-up drain. */
export type NativeImageDrainStateV1=Readonly<{phase:"draining"|"cooldown";sinceMs:number}>;
/** 🧭️ What the manager does next: nothing, start a drain, wait for the running builds, stretch the image now (nothing runs below it), clear a drain nobody needs any more, give up a drain that outlived its bound, or keep spilling after a given-up drain until the next drain starts (the cooldown only delays the restart; it never re-admits new builds into the home image while the planner still wants to stretch it). */
export type NativeImageDrainActionV1="none"|"start"|"wait"|"grow"|"clear"|"give-up"|"cooldown";

/** 🧮️ Decides one step of the drain from its state, the clock, whether the planner wants to stretch the image and whether builds still run below it. Pure and language-agnostic.
 * @see ./🧪️tests/🐍️.py */
export function nativeImageDrainStepV1(input:Readonly<{state:NativeImageDrainStateV1|null;nowMs:number;wantsGrow:boolean;running:boolean}>):NativeImageDrainActionV1{
 const{state,nowMs}=input;
 if(state===null)return input.wantsGrow?"start":"none";
 if(state.phase==="cooldown")return!input.wantsGrow?"clear":nowMs-state.sinceMs>=protocol.cooldownSeconds*1000?"start":"cooldown";
 if(!input.wantsGrow)return"clear";
 if(!input.running)return"grow";
 return nowMs-state.sinceMs>protocol.drainMaximumSeconds*1000?"give-up":"wait";
}
/** 📖️ The drain state of a partition directory, `null` when there is none or it is unreadable. */
export function readNativeImageDrainV1(directory:string):NativeImageDrainStateV1|null{
 try{const row=JSON.parse(readFileSync(join(directory,protocol.file),"utf8")) as NativeImageDrainStateV1;return(row.phase==="draining"||row.phase==="cooldown")&&Number.isSafeInteger(row.sinceMs)?row:null;}catch{return null;}
}
/** ✍️ Records the drain state of a partition directory atomically; `null` clears it. */
export function writeNativeImageDrainV1(directory:string,state:NativeImageDrainStateV1|null):void{
 const path=join(directory,protocol.file);
 if(state===null){rmSync(path,{force:true});return;}
 const temporary=path+"."+process.pid+".tmp";writeFileSync(temporary,JSON.stringify(state),{mode:0o600});renameSync(temporary,path);
}
/** 🚪️ Whether new lane acquisitions must spill into shards: while a drain or its cooldown stands. */
export const nativeImageDrainSpillsV1=(state:NativeImageDrainStateV1|null):boolean=>state!==null;
