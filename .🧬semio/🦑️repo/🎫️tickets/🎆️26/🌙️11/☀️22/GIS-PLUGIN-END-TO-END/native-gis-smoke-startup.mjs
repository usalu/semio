import { setTimeout as pause } from "node:timers/promises";

/** Recognizes a terminal store refusal before the gateway session exists. */
export function retryableNativeGisStartup({code,initialized,dependencyTimeout}) {
  return code===75 && !initialized && dependencyTimeout;
}

/** Preserves the underlying startup failure when the retry window ends. */
export class NativeGisDependencyStoreWait extends Error {
  constructor(cause) { super("Native gateway dependency store did not answer before initialization", {cause}); }
}

/** Retries only a confirmed transient startup failure within the same smoke request. */
export async function retryNativeGisStartup(probe, policy={}) {
  const {now=Date.now,pause:wait=pause,report=()=>{},maximumMilliseconds=300_000,intervalMilliseconds=20_000}=policy;
  const deadline=now()+maximumMilliseconds;
  for(;;){
    try{return await probe();}
    catch(error){
      const available=deadline-now();
      if(!(error instanceof NativeGisDependencyStoreWait)||available<=0)throw error;
      const delay=Math.min(available,intervalMilliseconds);
      report(delay);
      await wait(delay);
      if(now()>=deadline)throw error;
    }
  }
}
