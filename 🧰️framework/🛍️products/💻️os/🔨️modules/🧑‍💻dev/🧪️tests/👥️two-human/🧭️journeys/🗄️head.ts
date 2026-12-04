/** 🗄️ Waits for an authoritative document sequence to advance. */
export async function waitForHubAdvanceV1(read:()=>Promise<number|string|null>,before:number,signal:AbortSignal,attempts=40,delayMs=250):Promise<number|null>{
 for(let i=0;i<attempts;i++){
  signal.throwIfAborted();
  const head=await read();
  signal.throwIfAborted();
  if(typeof head==="number"&&Number.isSafeInteger(head)&&head>before)return head;
  if(i+1<attempts&&delayMs>0)await new Promise<void>((resolve,reject)=>{
   const abort=()=>{clearTimeout(timer);reject(signal.reason??Error("Cancelled"))};
   const timer=setTimeout(()=>{signal.removeEventListener("abort",abort);resolve()},delayMs);
   signal.addEventListener("abort",abort,{once:true});
   if(signal.aborted)abort();
  });
 }
 return null;
}
