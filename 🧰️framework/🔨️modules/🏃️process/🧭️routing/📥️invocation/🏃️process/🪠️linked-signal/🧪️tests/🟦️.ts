import{expect,test}from"bun:test";
import{linkSignalsV1}from"../🟦️.ts";

const counting=(signal:AbortSignal)=>{const live=new Set<unknown>(),add=signal.addEventListener.bind(signal),remove=signal.removeEventListener.bind(signal);signal.addEventListener=((type:string,listener:EventListenerOrEventListenerObject,options?:AddEventListenerOptions|boolean)=>{live.add(listener);add(type,listener,options);})as typeof signal.addEventListener;signal.removeEventListener=((type:string,listener:EventListenerOrEventListenerObject,options?:EventListenerOptions|boolean)=>{live.delete(listener);remove(type,listener,options);})as typeof signal.removeEventListener;return live;};

test("released links leave no listener on a long-lived parent signal however many were made",()=>{
 const parent=new AbortController().signal,live=counting(parent);
 for(let index=0;index<50_000;index++){const own=new AbortController(),link=linkSignalsV1([parent,own.signal]);link.release();}
 expect(live.size).toBe(0);
 const held=Array.from({length:10},()=>linkSignalsV1([parent,new AbortController().signal]));
 expect(live.size).toBe(10);
 for(const link of held)link.release();
 expect(live.size).toBe(0);
});

test("a link aborts with the first aborted source's reason and releases itself",()=>{
 const parent=new AbortController(),own=new AbortController(),live=counting(parent.signal),link=linkSignalsV1([parent.signal,own.signal]);
 const reason=Error("stop");own.abort(reason);
 expect(link.signal.aborted).toBe(true);expect(link.signal.reason).toBe(reason);expect(live.size).toBe(0);
 const early=new AbortController();early.abort("early");
 expect(linkSignalsV1([parent.signal,early.signal]).signal.reason).toBe("early");
 const late=linkSignalsV1([parent.signal]);parent.abort("parent");
 expect(late.signal.reason).toBe("parent");
});
