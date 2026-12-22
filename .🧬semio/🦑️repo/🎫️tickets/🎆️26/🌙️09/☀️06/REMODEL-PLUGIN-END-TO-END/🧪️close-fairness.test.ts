import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {join,resolve} from "node:path";
import {mkdirSync,writeFileSync,readFileSync} from "node:fs";
import {pathToFileURL} from "node:url";
import {loadTurnBootstrapCompositionFixture} from "@semio-tech/framework-actor/testing/fixtures";
import {KernelOriginalBootstrapStock,originalBootstrapStockFromWire} from "@semio-tech/framework-actor/retained-turn/bootstrap";
import {APP_CHANNEL_VERSION} from "@semio-tech/framework-os";
import {guestFactorySource,noCoreModule} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/✂️worker-vm-source/🟦️.ts";
import {pluginComponentBridgeSource} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts";
import {hostShimSource} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🪢️host-shim-source/🟦️.ts";
const fixture=JSON.parse(readFileSync(join(import.meta.dir,"🧪️close-fairness.json"),"utf8"));
function candidate(s:string):string {const edits:[string,string][]=[
 [`  const exclusive = (run, cleanup = false) => {
    const work = sourceTail.then(async () => {
      const guestFault = hostShim.__guestFault();
      if (guestFault !== undefined) throw guestFault;
      const refusal = nativeRefusalError(originalSource.nativeRefusal, refusalDetail);
      if (refusal !== undefined) throw refusal;
      if (contextReady) await succession.advance();
      if (cleanup) originalSource.spendReserve(); else originalSource.requireStock(succession.refusal);
      return run();`,`  const prepareExclusive = async (cleanup) => {
    const guestFault = hostShim.__guestFault();
    if (guestFault !== undefined) throw guestFault;
    const refusal = nativeRefusalError(originalSource.nativeRefusal, refusalDetail);
    if (refusal !== undefined) throw refusal;
    if (contextReady) await succession.advance();
    if (cleanup) originalSource.spendReserve(); else originalSource.requireStock(succession.refusal);
  };
  const exclusive = (run, cleanup = false) => {
    const work = sourceTail.then(async () => {
      await prepareExclusive(cleanup);
      return run();`],
 ['    closeOriginal: async () => {','    closeOriginal: () => {\n      const work = sourceTail.then(async () => {'],
 ['      if (jobsStarted) await fundedJob(undefined, (funds) => funds.close(jobs), true);','      if (jobsStarted) { await prepareExclusive(true); await originalSourceJob(originalSource, (receipt) => originalReturn.receipt(receipt), originalJobWallUs(undefined), (funds) => funds.close(jobs), true); }'],
 ['      let previousCloseWasEmpty = false;\n      for (;;) {','      let previousCloseWasEmpty = false;\n      let closeTurns = 0;\n      for (;;) {\n        if (++closeTurns % 32 === 0) await new Promise((resolve) => setTimeout(resolve, 0));'],
 ['        previousCloseWasEmpty = emptyClose;\n      }\n    },\n    poll:','        previousCloseWasEmpty = emptyClose;\n      }\n      });\n      sourceTail = work.then(() => {}, () => {});\n      return work;\n    },\n    poll:']];for(const [a,b] of edits){if(s.split(a).length!==2)throw Error("candidate changed");s=s.replace(a,b)}return s}
test("accounted semantic close yields a task and keeps every receipt",async()=>{
 const dir=resolve(import.meta.dir,"🗑️generated/close-fairness");mkdirSync(dir,{recursive:true});
 writeFileSync(join(dir,"bridge.js"),(process.env.SEMIO_CLOSE_BASELINE === "1" ? pluginComponentBridgeSource("fixture_component") : candidate(pluginComponentBridgeSource("fixture_component"))));writeFileSync(join(dir,"🟨️.js"),hostShimSource());
 writeFileSync(join(dir,"fixture_component.js"),guestFactorySource(`let staged; let closeCalls=0; const receipt=()=>({input:staged.input,spent:{copiedItems:0n,copiedBytes:0n,retainedCapacityBytes:0n,releasedBytes:0n},workUnitsSpent:0n}); export const reactor={channelVersion:async()=>${APP_CHANNEL_VERSION},stageActorContextBudget:b=>{staged=b},admitActorContext:async()=>({...receipt(),ready:true}),admitActorInput:async()=>({...receipt(),ready:true,disposition:"admitted"}),poll:async()=>{globalThis.__fairPolls=(globalThis.__fairPolls??0)+1;throw Object.assign(Error("semantic"),{payload:{...receipt(),failure:{tag:"semantic"}}})},closeActorContext:async()=>{closeCalls++;globalThis.__closeCalls=closeCalls;return {...receipt(),workUnitsSpent:closeCalls<=${fixture.closeTurns}?1n:0n,complete:closeCalls>${fixture.closeTurns},blocked:false}}};`));
 const stock=new KernelOriginalBootstrapStock(originalBootstrapStockFromWire(await loadTurnBootstrapCompositionFixture()));const original=stock.admit(),received:number[]=[],work:number[]=[],held:unknown[]=[];const bridge=await import(pathToFileURL(join(dir,"bridge.js")).href+"?"+Date.now());const api=await bridge.createActorApi("fairness",1n,original,()=>BigInt(Math.floor(performance.now()*1000)),{receipt(r:any){received.push(Number(r.input.epoch));work.push(Number(r.workUnitsSpent));stock.receive(original,r)},hold(r:unknown){held.push(r);stock.hold(original,r)},succeed:async()=>stock.succeed(original)},noCoreModule);
 let first:any;try{await api.poll([],undefined,undefined,{maxEffects:1,maxPatchBytes:1,maxFrames:1})}catch(e){first=e}expect(api.isTerminalPollError(first)).toBe(true);
 let timer=false,atTimer=0;setTimeout(()=>{timer=true;atTimer=(globalThis as any).__closeCalls},0);const closing=api.closeOriginal();const queued=api.poll([],undefined,undefined,{maxEffects:1,maxPatchBytes:1,maxFrames:1}).then(()=>"resolved",()=>"rejected");const close=await closing;await queued;expect((globalThis as any).__fairPolls).toBe(1);
 expect(close.sourceClosed).toBe(fixture.expectedSourceClosed);expect(timer).toBe(true);expect(atTimer).toBeGreaterThan(0);expect(atTimer).toBeLessThan(fixture.closeTurns);expect((globalThis as any).__closeCalls).toBe(fixture.closeTurns+1);expect(held).toEqual([]);expect(work.reduce((a,b)=>a+b,0)).toBe(fixture.expectedWork+1);expect(new Set(received).size).toBe(received.length);expect(received).toEqual([...received].sort((a,b)=>a-b));
 const db=new Database(":memory:");try{const oracle=db.query("select ?1 + 1 as calls").get(fixture.closeTurns) as {calls:number};expect((globalThis as any).__closeCalls).toBe(oracle.calls)}finally{db.close()}
});

test("blocked close remains pending and retry returns the same source",async()=>{
 const dir=resolve(import.meta.dir,"🗑️generated/close-fairness-retry");mkdirSync(dir,{recursive:true});writeFileSync(join(dir,"bridge.js"),candidate(pluginComponentBridgeSource("fixture_component")));writeFileSync(join(dir,"🟨️.js"),hostShimSource());
 writeFileSync(join(dir,"fixture_component.js"),guestFactorySource(`let staged;let calls=0;const receipt=()=>({input:staged.input,spent:{copiedItems:0n,copiedBytes:0n,retainedCapacityBytes:0n,releasedBytes:0n},workUnitsSpent:0n});export const reactor={channelVersion:async()=>${APP_CHANNEL_VERSION},stageActorContextBudget:b=>{staged=b},admitActorContext:async()=>({...receipt(),ready:true}),admitActorInput:async()=>({...receipt(),ready:true,disposition:"admitted"}),poll:async()=>{throw Object.assign(Error("semantic"),{payload:{...receipt(),failure:{tag:"semantic"}}})},closeActorContext:async()=>{calls++;return {...receipt(),complete:calls>1,blocked:calls===1 && ${fixture.retry.blockedFirst}}}};`));
 const stock=new KernelOriginalBootstrapStock(originalBootstrapStockFromWire(await loadTurnBootstrapCompositionFixture()));const original=stock.admit(),received:number[]=[],held:unknown[]=[];const bridge=await import(pathToFileURL(join(dir,"bridge.js")).href+"?"+Date.now());const api=await bridge.createActorApi("retry",1n,original,()=>BigInt(Math.floor(performance.now()*1000)),{receipt(r:any){received.push(Number(r.input.epoch));stock.receive(original,r)},hold(r:unknown){held.push(r);stock.hold(original,r)},succeed:async()=>stock.succeed(original)},noCoreModule);
 try{await api.poll([],undefined,undefined,{maxEffects:1,maxPatchBytes:1,maxFrames:1})}catch{} const pending=await api.closeOriginal(),closed=await api.closeOriginal();expect(pending.sourceClosed).toBe(fixture.retry.firstSourceClosed);expect(closed.sourceClosed).toBe(fixture.retry.secondSourceClosed);expect(closed.operation).toBe(pending.operation);expect(closed.generation).toBe(pending.generation);expect(held).toEqual([]);expect(new Set(received).size).toBe(received.length);
});
