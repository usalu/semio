import {processIdentityOfV1,type ProcessIdentityV1} from "../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {observeTreeMegabytesV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts";

/** 🎯️ Prices only the single live compiler tree whose process birth the health operation owns. */
export function createEditHealthCompilerObservationV1(ports:Readonly<{owner:number;identity:(pid:number)=>ProcessIdentityV1|undefined;observe:(pid:number)=>Promise<number|null>}>={owner:process.pid,identity:processIdentityOfV1,observe:observeTreeMegabytesV1}){
 let current:ProcessIdentityV1|undefined;
 return Object.freeze({
  register(pid:number,kill:()=>void):()=>void{const identity=ports.identity(pid);if(current||!identity){kill();throw Error("Unique identifiable TypeScript compiler required");}current=identity;return()=>{if(current===identity)current=undefined;};},
  async observe(pid:number):Promise<number|null>{if(pid!==ports.owner)return null;const owned=current;if(!owned)return 0;const before=ports.identity(owned.pid);if(!before||before.startMs!==owned.startMs)return null;const measured=await ports.observe(owned.pid),after=ports.identity(owned.pid);return current===owned&&after?.startMs===owned.startMs?measured:null;}
 });
}
