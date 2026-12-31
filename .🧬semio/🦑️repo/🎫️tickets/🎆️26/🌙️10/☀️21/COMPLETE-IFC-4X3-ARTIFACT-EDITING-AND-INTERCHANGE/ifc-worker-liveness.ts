/** ⏱️ Bounded inactivity detection using an injectable cancellable clock. */
export interface IfcLivenessClock { schedule(delay:number,callback:()=>void):()=>void }
export class IfcWorkerLivenessError extends Error {
 constructor(){super("ifc.worker.inactive");this.name="IfcWorkerLivenessError"}
}
export class IfcLivenessDeadline {
 private cancel:()=>void=()=>{};
 private generation=0;
 private closed=false;
 constructor(private readonly clock:IfcLivenessClock,private readonly expired:()=>void,private readonly startup=120_000,private readonly idle=300_000,private readonly grace=5_000){this.arm(startup)}
 private arm(delay:number){
  this.cancel();const generation=++this.generation;
  this.cancel=this.clock.schedule(delay,()=>{if(this.closed||generation!==this.generation)return;this.cancel=this.clock.schedule(this.grace,()=>{if(this.closed||generation!==this.generation)return;this.closed=true;this.cancel=()=>{};this.expired()})});
 }
 ready(){if(!this.closed)this.arm(this.idle)}
 progress(){if(!this.closed)this.arm(this.idle)}
 close(){if(this.closed)return;this.closed=true;++this.generation;this.cancel();this.cancel=()=>{}}
}
export const ifcLivenessClock:IfcLivenessClock={schedule(delay,callback){const timer=setTimeout(callback,delay);return()=>clearTimeout(timer)}};
