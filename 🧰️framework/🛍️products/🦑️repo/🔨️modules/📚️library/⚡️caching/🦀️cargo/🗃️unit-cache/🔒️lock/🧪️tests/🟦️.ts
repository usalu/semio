/** 💤️ Contract: a pause on a long-lived signal leaves no listener behind. The garbage watcher sleeps once a second for up to two hours on the one signal of its process (and lane waiters loop on theirs) with the shared `sleepUnlessAborted`, so every pause that ends by its timer removes its abort listener; an abort ends a pending pause: the shared helper resolves, `sleepV1` rejects with the signal's reason so a waiting loop unwinds.
 * @see ../🟦️.ts
 * @see ../../../../../../../../../🔨️modules/⏳️async/🔔️event-wait/🟦️.ts */
import {expect,test} from "bun:test";
import {sleepUnlessAborted} from "../../../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";
import {sleepV1} from "../🟦️.ts";

/** 👂️ A signal that counts the abort listeners it holds. */
function countingSignal(){
 const controller=new AbortController(),signal=controller.signal,held=new Set<unknown>(),add=signal.addEventListener.bind(signal),remove=signal.removeEventListener.bind(signal);
 signal.addEventListener=((type:string,listener:EventListenerOrEventListenerObject,options?:AddEventListenerOptions)=>{held.add(listener);add(type as "abort",listener,options);}) as typeof signal.addEventListener;
 signal.removeEventListener=((type:string,listener:EventListenerOrEventListenerObject,options?:EventListenerOptions)=>{held.delete(listener);remove(type as "abort",listener,options);}) as typeof signal.removeEventListener;
 return {controller,signal,held};
}

for(const [name,sleep,rejects] of [["sleepUnlessAborted",sleepUnlessAborted,false],["sleepV1",sleepV1,true]] as const)test(`${name}: a thousand pauses that end by their timer leave no listener on the signal; an abort ${rejects?"rejects":"resolves"} a pending pause at once`,async()=>{
 const {controller,signal,held}=countingSignal();
 for(let round=0;round<1000;round++)await sleep(0,signal);
 expect(held.size).toBe(0);
 const pending=sleep(60000,signal);expect(held.size).toBe(1);
 const started=Date.now();controller.abort(new Error("cancelled"));
 if(rejects)await expect(pending).rejects.toThrow("cancelled");else await expect(pending).resolves.toBeUndefined();
 expect(Date.now()-started).toBeLessThan(1000);expect(held.size).toBe(0);
 if(rejects)await expect(sleep(1,signal),"an aborted signal rejects at once").rejects.toThrow("cancelled");else await expect(sleep(60000,signal),"an aborted signal resolves at once").resolves.toBeUndefined();
});
