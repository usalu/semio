type Phase = "producer" | "observation";
type Waiter = {phase:Phase;signal:AbortSignal;resolve:(release:()=>void)=>void;reject:(reason:unknown)=>void;abort:()=>void};

/** 🔒️ Keeps Cargo producers and provenance observations in separate, cancellable phases. */
export class CargoProvenanceGateV1 {
 private phase:Phase|undefined;
 private active=0;
 private readonly waiting:Waiter[]=[];
 acquire(phase:Phase,signal:AbortSignal):Promise<()=>void>{
  if(signal.aborted)return Promise.reject(signal.reason);
  return new Promise((resolve,reject)=>{
   const waiter:Waiter={phase,signal,resolve,reject,abort:()=>{
    const index=this.waiting.indexOf(waiter);
    if(index<0)return;
    this.waiting.splice(index,1);reject(signal.reason);this.drain();
   }};
   signal.addEventListener("abort",waiter.abort,{once:true});
   this.waiting.push(waiter);this.drain();
  });
 }
 private drain():void{
  while(this.waiting.length){
   const next=this.waiting[0]!;
   if(this.active>0&&this.phase!==next.phase)return;
   this.waiting.shift();next.signal.removeEventListener("abort",next.abort);
   this.phase=next.phase;this.active++;
   let released=false;
   next.resolve(()=>{if(released)return;released=true;if(--this.active===0)this.phase=undefined;this.drain();});
  }
 }
}
