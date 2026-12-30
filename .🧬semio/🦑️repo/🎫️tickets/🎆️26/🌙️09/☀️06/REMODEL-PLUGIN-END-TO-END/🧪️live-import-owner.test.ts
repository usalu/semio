import { expect, test } from "bun:test";
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";
const root="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects";
async function fixture() {
 const source=await Bun.file(`${root}/🟦️.ts`).text(), start=source.indexOf("const IMPORT_RERUN_LIMIT = 8;"), end=source.indexOf("/**\n * 📦️ Loads a pack", start);
 if(start<0 || end<0) throw new Error("live owner anchors changed");
 const js=new Bun.Transpiler({loader:"ts"}).transformSync(source.slice(start,end));
 const {awaitImportTerminalV1}=await import(pathToFileURL(resolve(root,"🏁️import-terminal/🟦️.ts")).href);
 const completions=new Set<(e:any)=>void>(), terminals=new Set<(e:any)=>void>(); let calls=0,cancels=0,release=0;
 const handle={subscribeOperationCompletions:(_:number,fn:(v:any)=>void)=>{completions.add(fn);return()=>completions.delete(fn)},subscribeOperationTerminals:()=>()=>{}};
 const subscribeAck=(_:number,fn:(v:any)=>void)=>{terminals.add(fn);return()=>terminals.delete(fn)};
 const task=()=>({admit(){},cancel(){cancels++},end(){}});
 const factory=new Function("awaitImportTerminalV1","beginDispatchedOperationTaskV1","subscribeAcknowledgedImportTerminalV1","startedTypedOperationV1","typedOperationCancellationActionV1","backgroundWorkOvertakenV1","OPERATION_SETTLE_WATCHDOG_MS",js+"\nreturn dispatchOwnedImportV1;");
 const run=factory(awaitImportTerminalV1,task,subscribeAck,(v:any)=>v==null?undefined:{operation:BigInt(v.operationId),generationValue:BigInt(v.generation)},()=>({}), (code:string)=>code==="interactive-job.stale",100);
 const signal=new AbortController();
 const request={core:{sessionWorkRef:{current:{begin:()=>()=>{release++}}},operationRevealDelay:1,onActionRef:{current:async()=>({kind:"applied"})}},handle,session:{pluginId:"p",instanceId:1,app:{controllerId:"c"}},current:()=>true,title:"photo",signal:signal.signal,effectOwner:{},action:"import",apply:async()=>{},dispatch:async(sink:any)=>{calls++;await sink({output:{operationId:String(calls),generation:"0"}},{});}};
 return {run:(override?:AbortSignal)=>run({...request,signal:override??request.signal}),signal,get calls(){return calls},get cancels(){return cancels},get releases(){return release},complete:(operation:bigint,fault?:unknown)=>{for(const fn of completions)fn({operation,instanceId:1,fault})},ack:(operation:bigint,lane="terminal")=>{for(const fn of terminals)fn({token:{operation},lane})}};
}
const tick=async()=>{for(let i=0;i<8;i++)await Promise.resolve()};
test("live owner serializes the next file until both actual signals",async()=>{const f=await fixture();const first=f.run(),second=f.run();await tick();expect(f.calls).toBe(1);f.complete(1n);await tick();expect(f.calls).toBe(1);f.ack(1n);await first;await tick();expect(f.calls).toBe(2);f.ack(2n);f.complete(2n);await second;expect(f.releases).toBe(2)});
test("live owner retries stale only after its acknowledged fault",async()=>{const f=await fixture();const p=f.run();await tick();f.complete(1n,{fault:{code:"interactive-job.stale"}});await tick();expect(f.calls).toBe(1);f.ack(1n,"fault");await tick();expect(f.calls).toBe(2);f.complete(2n);f.ack(2n);await p});
test("live owner cancels after admission and rejects the sequence",async()=>{const f=await fixture();const p=f.run();await tick();f.signal.abort(new Error("cancelled"));await expect(p).rejects.toThrow("cancelled");expect(f.cancels).toBe(1);expect(f.releases).toBe(1)});

test("cancelling a queued file does not unblock a later file ahead of the current owner",async()=>{const f=await fixture();const first=f.run(),controller=new AbortController(),cancelled=f.run(controller.signal),last=f.run();await tick();expect(f.calls).toBe(1);controller.abort(new Error("cancelled-queued"));await expect(cancelled).rejects.toThrow("cancelled-queued");await tick();expect(f.calls).toBe(1);f.complete(1n);f.ack(1n);await first;await tick();expect(f.calls).toBe(2);f.complete(2n);f.ack(2n);await last;expect(f.releases).toBe(3)});
