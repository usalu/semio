import{expect,test}from"bun:test";
import{rmSync}from"node:fs";
import{resolve}from"node:path";
import{Database}from"bun:sqlite";
const base=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed"),{sealedEntryOfV1}=await import(base+"/🟦️.ts"),{resolveSealedImplementationV1}=await import(base+"/📤️promotion/🟦️.ts"),{fixtureCaptureV1,fixtureEntryV1,makeFixtureWorkspaceV1,setFixtureTreeV1,testPolicyV1,waitingPolicyV1}=await import(base+"/🧪️tests/🧫️fixtures/🟦️.ts");
for(const cancel of[false,true])test(cancel?"cancellation while waiting holds no lock":"capacity waiting does not block a peer",async()=>{
 const root=makeFixtureWorkspaceV1(),entry=sealedEntryOfV1(root,fixtureEntryV1,testPolicyV1),stop=new AbortController(),db=new Database(":memory:");let release!:()=>void,arrived!:()=>void,captures=0;
 const waiting=new Promise<void>(resolve=>{arrived=resolve;}),gate=new Promise<void>(resolve=>{release=resolve;}),capture=fixtureCaptureV1(root,fixtureEntryV1,()=>{captures++;});
 try{
  await resolveSealedImplementationV1(root,entry,{capture,policy:testPolicyV1});setFixtureTreeV1(root,"B");captures=0;
  const pending=resolveSealedImplementationV1(root,entry,{capture,policy:waitingPolicyV1,signal:stop.signal,due:async()=>{arrived();await Promise.race([gate,new Promise<never>((_,reject)=>stop.signal.addEventListener("abort",()=>reject(stop.signal.reason),{once:true}))]);}}).catch(error=>error);
  await waiting;let finished=false;const peer=resolveSealedImplementationV1(root,entry,{capture,policy:waitingPolicyV1}).then(value=>{finished=true;return value;});
  await new Promise(resolve=>setTimeout(resolve,200));const before=finished;if(cancel)stop.abort(Error("cancelled"));else release();
  await peer;const count=captures;await pending;const expected=db.query("SELECT 1 AS peer,0 AS after").get() as {peer:number;after:number};expect(before).toBe(Boolean(expected.peer));expect(captures-count).toBe(expected.after);
 }finally{stop.abort();release?.();db.close();rmSync(root,{recursive:true,force:true});}
});
