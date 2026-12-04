import {existsSync,mkdirSync,readFileSync,rmSync,statSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import policy from "./🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {landOverlayMarkerV1} from "../🟦️.ts";
import {refuseLandV1} from "../../📖️texts/🟦️.ts";

/** 🎰️ The pool of warm overlays: how many there are and how their folders are named. */
export type LandOverlaySlotPolicyV1=Readonly<{version:1;count:number;prefix:string}>;
/** 🎰️ What is known of one slot: its folder name, whether a live run holds it and whether it holds a finished clone (a marker) that only needs bringing up to date. */
export type LandOverlaySlotStateV1=Readonly<{name:string;busy:boolean;warm:boolean}>;
/** 🔌️ The ports of taking a slot: whether a process is alive and the pid of this process. */
export type LandOverlaySlotPortsV1=Readonly<{alive?:(pid:number)=>boolean;pid?:number}>;
/** 🔒️ A slot taken for one run: the overlay folder and the release of its lock. */
export type LandOverlaySlotTakenV1=Readonly<{overlay:string;release:()=>void}>;

const alive=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch(error){return (error as NodeJS.ErrnoException).code==="EPERM";}};

/** 🛡️ Reads the slot policy under its closed schema.
 * @see ./🧬️schema/🔣️.json */
export function readLandOverlaySlotPolicyV1(value:unknown=policy,definitions:unknown=schema):LandOverlaySlotPolicyV1{
 const errors=validateJsonSchemaSubset({$ref:"#/definitions/Policy"},value,definitions as never);
 if(errors.length)throw Error("land-overlay-slots-invalid:"+JSON.stringify(errors[0]));
 return value as LandOverlaySlotPolicyV1;
}

/** 🏷️ The folder names of the slots in order: `warm-0`, `warm-1`, ... */
export const landOverlaySlotNamesV1=(limits:LandOverlaySlotPolicyV1=readLandOverlaySlotPolicyV1()):readonly string[]=>Array.from({length:limits.count},(_,index)=>`${limits.prefix}-${index}`);

/** 🎯️ The slot a run takes: the first free slot that is warm (its clone only needs the difference to the live tree), else the first free one (cloned whole, once); nothing when every slot is held. */
export function landPickOverlaySlotV1(states:readonly LandOverlaySlotStateV1[]):string|undefined{
 const free=states.filter(state=>!state.busy);
 return (free.find(state=>state.warm)??free[0])?.name;
}

/** 🔒️ Takes one slot of the pool below `base` for this process: a slot whose lock names a live process of another run is busy, one left by a dead process is taken over. Every run of every lane shares the same few warm overlays, so a landing never pays for a clone of the whole tree after the first one of its slot; a pool that is fully held refuses with the busy text.
 * @see ../🧭️flow/🟦️.ts the landing that takes it */
export function landTakeOverlaySlotV1(base:string,ports:LandOverlaySlotPortsV1={},limits:LandOverlaySlotPolicyV1=readLandOverlaySlotPolicyV1()):LandOverlaySlotTakenV1{
 const isAlive=ports.alive??alive,self=ports.pid??process.pid;
 mkdirSync(resolve(base),{recursive:true});
 const held=new Set<string>();
 for(let attempt=0;attempt<limits.count*2+2;attempt++){
  const states=landOverlaySlotNamesV1(limits).map(name=>{
   const lock=join(base,name+".lock");let busy=held.has(name);
   if(!busy&&existsSync(lock)){
    let pid=0;try{pid=Number(readFileSync(join(lock,"pid"),"utf8"));}catch{}
    const fresh=pid===0&&Date.now()-statSync(lock).mtimeMs<10000;
    if(fresh||(pid>0&&pid!==self&&isAlive(pid)))busy=true;else rmSync(lock,{recursive:true,force:true});
   }
   return {name,busy,warm:existsSync(join(base,name,landOverlayMarkerV1))};
  }),name=landPickOverlaySlotV1(states);
  if(name===undefined)break;
  const lock=join(base,name+".lock");
  try{mkdirSync(lock);writeFileSync(join(lock,"pid"),String(self));return {overlay:join(base,name),release:()=>rmSync(lock,{recursive:true,force:true})};}
  catch(error){if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error;held.add(name);}
 }
 throw refuseLandV1("refused","overlay.busy",{lane:limits.prefix});
}
