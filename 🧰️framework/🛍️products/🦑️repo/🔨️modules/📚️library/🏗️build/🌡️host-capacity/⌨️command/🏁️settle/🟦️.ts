/** ⛳️ Seconds-scale bound, in milliseconds, that the `capacity run` wrapper may stay alive after the status of its command is known: a normal wrapper leaves within a second, so only a wrapper that a leftover handle or a promise that never settles keeps alive reaches it. */
export const CAPACITY_SETTLE_MILLISECONDS_V1=60000;

/** ⛳️ The two moments the wrapper reports: the command ended (`exited`, before the grant is released and the scheduler job completes) and the run returned (`returned`, nothing is left to wait for). */
export type CapacitySettleV1=Readonly<{exited:(status:number)=>void;returned:(status:number)=>void}>;

const phases={exited:{en:"the command ended",de:"der Befehl endete"},returned:{en:"the run returned",de:"der Lauf kehrte zurück"}} as const;

/** ⛳️ The documented terminal path of `capacity run`: once the command's status is known an unreferenced timer starts; a wrapper that ends by itself never feels it, a wrapper that is still alive when it fires names the phase it was kept alive after in both languages and leaves with the status of its command, so the caller of a build never waits on a wrapper whose work is done. The timer never keeps the process alive and a later report only updates the status and the phase.
 * @see https://bun.sh/docs/api/spawn */
export function createCapacitySettleV1(ports:Readonly<{milliseconds?:number;exit?:(status:number)=>void;write?:(line:string)=>void}>={}):CapacitySettleV1{
 const milliseconds=ports.milliseconds??CAPACITY_SETTLE_MILLISECONDS_V1,exit=ports.exit??((status:number)=>process.exit(status)),write=ports.write??((line:string)=>{process.stderr.write(line+"\n");});
 let timer:ReturnType<typeof setTimeout>|undefined,phase:keyof typeof phases="exited",code=0;
 const report=(next:keyof typeof phases)=>(status:number):void=>{
  phase=next;code=status;
  if(timer!==undefined)return;
  timer=setTimeout(()=>{
   try{write(`[capacity] still alive ${Math.round(milliseconds/1000)} s after ${phases[phase].en}; leaving with status ${code} / [capacity] noch ${Math.round(milliseconds/1000)} s nach dem Ende aktiv (${phases[phase].de}); Beendigung mit Status ${code}`);}catch{}
   exit(code);
  },milliseconds);
  timer.unref();
 };
 return Object.freeze({exited:report("exited"),returned:report("returned")});
}
