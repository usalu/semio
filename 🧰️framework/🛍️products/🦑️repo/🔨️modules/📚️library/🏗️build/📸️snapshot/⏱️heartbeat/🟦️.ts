type ClockV1=Readonly<{now:()=>number;start:(tick:()=>void,milliseconds:number)=>()=>void}>;
const clock:ClockV1={now:Date.now,start:(tick,milliseconds)=>{const timer=setInterval(tick,milliseconds);return ()=>clearInterval(timer);}};

/** 💓️ Reports elapsed time while a clone is pending and stops on every outcome. */
export async function snapshotCloneHeartbeatV1<T>(clone:()=>Promise<T>,report:(seconds:number)=>void,timing:ClockV1=clock):Promise<T>{
 const began=timing.now(),stop=timing.start(()=>report(Math.floor((timing.now()-began)/1000)),30000);
 try{return await clone();}finally{stop();}
}
