/** ⏱️ Runs a bounded transport operation, polling check-only cancellation while it is in flight. Network errors and timeouts return undefined; a thrown check value propagates exactly. */
export async function checkedFleetTransportV1<T>(work:(signal:AbortSignal)=>Promise<T>,milliseconds:number,check?:()=>void):Promise<T|undefined>{
 const controller=new AbortController();let cancelled=false,cancellation:unknown,poll:ReturnType<typeof setInterval>|undefined,timer:ReturnType<typeof setTimeout>|undefined;
 try{
  const deadline=new Promise<undefined>(resolve=>{timer=setTimeout(()=>{resolve(undefined);controller.abort();},milliseconds);});
  const cancellationCheck=new Promise<never>((_,reject)=>{if(check)poll=setInterval(()=>{try{check();}catch(error){cancelled=true;cancellation=error;reject(error);controller.abort();}},100);});
  return await Promise.race([work(controller.signal),deadline,cancellationCheck]);
 }catch{if(cancelled)throw cancellation;return undefined;}finally{if(timer)clearTimeout(timer);if(poll)clearInterval(poll);}
}
