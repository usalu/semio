/** 🪪 Waits only for an absent serving lease; duplicates, errors and cancellation fail immediately. */
export async function waitForOneServeLeaseV1<T>(read:()=>readonly T[],options:Readonly<{timeoutMs:number;intervalMs:number;now?:()=>number;sleep?:(ms:number)=>Promise<void>;signal?:AbortSignal}>):Promise<T>{
 const {timeoutMs,intervalMs,signal}=options,now=options.now??(()=>performance.now()),sleep=options.sleep??(ms=>new Promise(resolve=>setTimeout(resolve,ms)));
 if(!Number.isFinite(timeoutMs)||timeoutMs<0||!Number.isFinite(intervalMs)||intervalMs<=0)throw Error("invalid bounds");
 const deadline=now()+timeoutMs;
 for(;;){
  signal?.throwIfAborted();
  const leases=read();
  if(leases.length===1)return leases[0]!;
  if(leases.length!==0)throw Error("duplicate");
  const remaining=deadline-now();
  if(remaining<=0)throw Error("timeout");
  await sleep(Math.min(intervalMs,remaining));
 }
}
