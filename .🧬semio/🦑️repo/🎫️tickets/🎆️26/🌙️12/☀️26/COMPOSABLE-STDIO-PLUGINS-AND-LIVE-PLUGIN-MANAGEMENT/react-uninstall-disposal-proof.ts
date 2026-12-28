import assert from 'node:assert/strict';
import {fileURLToPath} from "node:url";
import { mock } from 'bun:test';
import { JSDOM } from 'jsdom';
import withdrawalCase from "./react-group-withdrawal.cases.json";
const dom = new JSDOM('<!doctype html><html><body></body></html>', {url:'http://localhost'});
Object.assign(globalThis, {window:dom.window, document:dom.window.document, navigator:dom.window.navigator, HTMLElement:dom.window.HTMLElement, IS_REACT_ACT_ENVIRONMENT:true});
const base = '../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/';
const route = fileURLToPath(new URL(base+'🧱️elements/🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx', import.meta.url)); 
let candidate:any;
mock.module(route, () => ({preparePluginModuleResilient: async()=>({handle:candidate,publish(){}})}));
let registryOwner: unknown;
mock.module(fileURLToPath(new URL(base+"🧱️elements/🔌️PluginRuntime/🧩️module-loader/🟦️.ts",import.meta.url)),()=>({
  pluginHandleHasActiveWorkV1: () => false,
  capturePreparedPluginModuleBatchV1: (rows: {handle: unknown}[], predecessors: unknown[], withdrawals: unknown[] = []) => ({ publish() {
    if (withdrawals.length) {
      assert.equal(rows.length, 0);
      assert.equal(withdrawals.length, 1);
      if (withdrawals[0] !== registryOwner) throw new Error("foreign registry owner");
      registryOwner = undefined;
      return;
    }
    assert.equal(rows.length, 1);
    if (predecessors[0] !== registryOwner) throw new Error("foreign registry owner");
    registryOwner = rows[0]?.handle;
    events.push("candidate published");
  } }),
}));
mock.module(fileURLToPath(new URL(base+"🧱️elements/🏛️ShellHost/🚪️program-retirement/🟦️.ts",import.meta.url)),()=>({captureProgramRetirementOwnersV1:()=>[],sameProgramRetirementOwnersV1:()=>true}));
mock.module(fileURLToPath(new URL(base+"🧱️elements/🛠️ShellHelpers/🔄️ui-refresh/🟦️.ts",import.meta.url)),()=>({buildActiveUtilityByWindowId:()=>undefined,sessionWindowInstances:()=>undefined}));
mock.module(fileURLToPath(new URL(base+"🧱️elements/🛠️ShellHelpers/📌️panel/🟦️.ts",import.meta.url)),()=>({panelJsonFromState:()=>undefined,parsePanelState:()=>undefined}));
mock.module(fileURLToPath(new URL(base+"🧱️elements/🏛️ShellHost/📨️window-invocation/🟦️.ts",import.meta.url)),()=>({encodeWindowActionInvocation:()=>undefined}));
mock.module(fileURLToPath(new URL(base+"🧱️elements/🏛️ShellHost/🔐️identity-binding/🟦️.ts",import.meta.url)),()=>({reloadRetainsActiveApp:()=>true}));
mock.module(fileURLToPath(new URL(base+"🧱️elements/🛠️ShellHelpers/🧩️extension-lifecycle/🟦️.ts",import.meta.url)),()=>({applyExtensionLedgerEventV1:()=>undefined,commitExtensionLedgerEventV1:()=>undefined,extensionInstallRefusalTextV1:()=>undefined,readExtensionLedgerV1:()=>undefined}));
const {renderHook, act, cleanup} = await import('@testing-library/react');
const {usePluginReloadCallbacks} = await import(base+'🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/🔄️reload-and-extension-callbacks/🟦️.ts');
const events:string[]=[];
const apps:any[]=[];
let finishOldDisposal!:()=>void;
let oldDisposalStarted!:()=>void;
const oldDisposing=new Promise<void>(resolve=>{oldDisposalStarted=resolve});
const oldDisposal=new Promise<void>(resolve=>{finishOldDisposal=resolve});
const old={pluginId:'root',dispose:async()=>{
  assert.equal(loaded.current[0]?.handle,candidate);
  assert.equal(registryOwner,candidate);
  events.push('old dispose');
  oldDisposalStarted();
  await oldDisposal;
}};
candidate={pluginId:'root',manifest:{version:'2.0.0',apps,dependencies:[{pluginId:'dep',version:'=1.0.0'}]},dispose:async()=>events.push('candidate dispose')};
const dep={pluginId:'dep',dispose:async()=>events.push('dep dispose')};
const loaded={current:[{handle:old,manifest:{version:'1.0.0',apps}},{handle:dep,manifest:{version:'1.0.0',apps}}]};
let hook:any;
const options:any={suppressedPluginIdsRef:{current:new Set()}, core:{scope:{storage:new Map()}, sealedInstancesRef:{current:{forget(){}}}, admitProgramRetirementRef:{current:async()=>{await hook.result.current.uninstallPlugin('dep');return null}}}, pluginOpInFlightRef:{current:new Set()}, loadedPluginsRef:loaded, sessionRef:{current:null}, dispatch:()=>{}, pluginSource:{id:'dev',acquireModule:async()=>({moduleUrl:'module',rebuiltAt:1})}, installPlugin:async()=> 'failed',directoryHomeOwnerRef:{current:null},backboneWorkerRef:{current:null},retireDirectoryHomeOwner:async()=>{},contributorInstancesRef:{current:new Map()},hostMode:false,pluginModuleUrlByIdRef:{current:new Map()},pluginArtifactRebuiltAtRef:{current:new Map()},recordPluginArtifactRebuiltAt(){},establishPrimarySession:async()=>{},primaryPluginId:'host',catalog:{extensions:[]},uiLocaleRef:{current:'en'},uiTerminologyRef:{current:'default'},extraWindowInstancesRef:{current:[]}};
const manualCommitted:[string,unknown][]=[];
options.core.persistProgramDocumentRef={current:async()=>{}};
options.onManualPluginUnloaded=(id:string,entry:unknown)=>manualCommitted.push([id,entry]);
hook=renderHook(()=>usePluginReloadCallbacks(options));
let outcome; await act(async()=>{outcome=await hook.result.current.reloadPlugin('root')});
assert.equal(outcome,'refused');assert.ok(!events.includes('dep dispose'));assert.ok(!events.includes('old dispose'));assert.ok(events.includes('candidate dispose'));
options.pluginOpInFlightRef.current.add('dep');events.length=0;await act(async()=>{outcome=await hook.result.current.reloadPlugin('root')});assert.equal(outcome,'failed');assert.ok(!events.includes('old dispose'));options.pluginOpInFlightRef.current.delete('dep');
options.suppressedPluginIdsRef.current.add('dep');events.length=0;await act(async()=>{outcome=await hook.result.current.reloadPlugin('root')});assert.equal(outcome,'failed');assert.ok(events.includes('candidate dispose'));
const ac=new AbortController();ac.abort();await act(async()=>{outcome=await hook.result.current.reloadPlugin('root',undefined,ac.signal)});assert.equal(outcome,'cancelled');
options.suppressedPluginIdsRef.current.clear();
events.length=0;
{
  const expected = await Bun.file(new URL("./react-single-candidate-cancel.cases.json", import.meta.url)).json();
  const { Database } = await import("bun:sqlite");
  const oracle = new Database(":memory:");
  const cancel = new AbortController();
  const started = Promise.withResolvers<void>(), finish = Promise.withResolvers<void>(), cleaned = Promise.withResolvers<void>();
  const previousDispose = candidate.dispose;
  const previousAdmission = options.core.admitProgramRetirementRef.current;
  let receivedSignal: AbortSignal | undefined;
  candidate.dispose = async () => { await finish.promise; cleaned.resolve(); };
  options.core.admitProgramRetirementRef.current = async (_owners: unknown, _current: unknown, work?: { signal: AbortSignal }) => {
    receivedSignal = work?.signal;
    started.resolve();
    assert.equal(work?.signal, cancel.signal);
    await new Promise<void>(resolve => cancel.signal.addEventListener("abort", () => resolve(), { once: true }));
    return null;
  };
  const pending = hook.result.current.reloadPlugin("root", undefined, cancel.signal);
  let cleanupCompleted = false;
  void cleaned.promise.then(() => { cleanupCompleted = true; });
  try {
    await started.promise;
    assert.equal(receivedSignal, cancel.signal);
    cancel.abort();
    const deadline = Promise.withResolvers<never>();
    const timer = setTimeout(() => deadline.reject(new Error("cancelled single reload is still waiting for unpublished cleanup")), 200);
    try { outcome = await Promise.race([pending, deadline.promise]); } finally { clearTimeout(timer); }
    const observed = { outcome, residentUnchanged: loaded.current[0]?.handle === old, claimReleased: !options.pluginOpInFlightRef.current.has("root"), cleanupCompleted };
    assert.deepEqual(observed, expected);
    const result = oracle.query("SELECT CASE WHEN ?1 AND ?2 AND NOT ?3 THEN 'cancelled' ELSE 'blocked' END AS outcome").get(Number(observed.residentUnchanged), Number(observed.claimReleased), Number(observed.cleanupCompleted)) as { outcome: string };
    assert.equal(result.outcome, observed.outcome);
  } finally {
    cancel.abort();
    finish.resolve();
    await pending;
    await cleaned.promise;
    candidate.dispose = previousDispose;
    options.core.admitProgramRetirementRef.current = previousAdmission;
    oracle.close();
  }
}
let admitReload!:()=>void; let resumeReload!:()=>void;
const admitting=new Promise<void>(resolve=>{admitReload=resolve});
const heldRetirement=new Promise<void>(resolve=>{resumeReload=resolve});
options.core.admitProgramRetirementRef.current=async()=>{
  admitReload(); await heldRetirement;
  return {retire:async()=>{events.push('unexpected retirement');return true},release:()=>events.push('refused retirement released')};
};
await act(async()=>{
  const pending=hook.result.current.reloadPlugin('root',1,undefined,{selectedPluginIds:new Set()});
  await admitting; options.suppressedPluginIdsRef.current.add('root'); resumeReload();
  outcome=await pending;
});
assert.equal(outcome,'refused');
assert.equal(loaded.current[0]?.handle,old);
assert.equal(options.suppressedPluginIdsRef.current.has('root'),true);
assert.deepEqual(events,['candidate dispose','refused retirement released']);
options.suppressedPluginIdsRef.current.clear();
events.length=0;
const directoryOwner={plugin:old};
options.directoryHomeOwnerRef.current=directoryOwner;
options.retireDirectoryHomeOwner=async(owner:unknown)=>{
  assert.equal(owner,directoryOwner);
  events.push('directory cleanup failed');
  throw Error('synthetic directory cleanup rejection');
};
options.core.admitProgramRetirementRef.current=async()=>({
  retire:async(commit?:()=>void)=>{
    commit?.();
    events.push("document retirement attempted");
    throw Error("synthetic retirement refusal after publication");
  },
  release:()=>events.push('reload retirement released'),
});
hook.rerender();
const foreignOwner={};
registryOwner=foreignOwner;
await act(async()=>{outcome=await hook.result.current.reloadPlugin('root')});
assert.equal(outcome,'failed');
assert.equal(registryOwner,foreignOwner);
assert.equal(loaded.current[0]?.handle,old);
assert.equal(options.directoryHomeOwnerRef.current,directoryOwner);
assert.deepEqual(events,['candidate dispose','reload retirement released']);
events.length=0;
registryOwner=old;
await act(async()=>{outcome=await hook.result.current.reloadPlugin('root')});
assert.equal(outcome,'loaded');
assert.equal(loaded.current[0]?.handle,candidate);
assert.equal(options.directoryHomeOwnerRef.current,null);
await oldDisposing;
assert.deepEqual(events,['candidate published','document retirement attempted','directory cleanup failed','reload retirement released','old dispose']);
finishOldDisposal();
events.length=0;
const failure=Error("synthetic disposer rejection");
const retired={pluginId:"disposed",dispose:async()=>{throw failure}};
const retiredEntry={handle:retired,manifest:{version:"1.0.0",apps}};
loaded.current=[retiredEntry];
options.core.admitProgramRetirementRef.current=async()=>({retire:async()=>true,release:()=>events.push("retirement released")});
options.core.sealedInstancesRef.current.forget=(handle:unknown)=>{assert.equal(handle,retired);events.push("sealed identity forgotten")};
options.pluginModuleUrlByIdRef.current.set("disposed","held module");
options.pluginArtifactRebuiltAtRef.current.set("disposed",1);
await act(async()=>{await assert.rejects(hook.result.current.uninstallPlugin("disposed"),error=>error===failure)});
assert.equal(loaded.current.length,0);
assert.equal(options.suppressedPluginIdsRef.current.has("disposed"),true);
assert.deepEqual(manualCommitted,[["disposed",retiredEntry]]);
assert.equal(options.pluginModuleUrlByIdRef.current.has("disposed"),false);
assert.equal(options.pluginArtifactRebuiltAtRef.current.has("disposed"),false);
assert.equal(options.pluginOpInFlightRef.current.has("disposed"),false);
assert.deepEqual(events.slice(-2),["sealed identity forgotten","retirement released"]);
for (const alreadySuppressed of [false,true]) {
  const removed={pluginId:"source-only",dispose:async()=>{}};
  loaded.current=[{handle:removed,manifest:{version:"1.0.0",apps}}];
  options.core.sealedInstancesRef.current.forget=()=>{};
  if(alreadySuppressed) options.suppressedPluginIdsRef.current.add(removed.pluginId);
  await act(async()=>hook.result.current.uninstallPlugin(removed.pluginId,undefined,"source",()=>true));
  assert.equal(loaded.current.length,0);
  assert.equal(options.suppressedPluginIdsRef.current.has(removed.pluginId),alreadySuppressed);
}
assert.deepEqual(manualCommitted,[["disposed",retiredEntry]]);
const groupDisposalStarted=Promise.withResolvers<void>(), finishGroupDisposal=Promise.withResolvers<void>(), groupDisposalComplete=Promise.withResolvers<void>();
let groupDisposed=false;
const grouped={pluginId:"group-member",dispose:async()=>{
  groupDisposalStarted.resolve();
  await finishGroupDisposal.promise;
  groupDisposed=true;
  groupDisposalComplete.resolve();
}};
loaded.current=[{handle:grouped,manifest:{version:"1.0.0",apps}}];
registryOwner=foreignOwner;
await act(async()=>{await assert.rejects(hook.result.current.uninstallPlugin(grouped.pluginId,undefined,"group"),/foreign registry owner/u)});
assert.equal(loaded.current[0]?.handle,grouped);
assert.equal(registryOwner,foreignOwner);
registryOwner=grouped;
options.pluginModuleUrlByIdRef.current.set(grouped.pluginId,"retired-module");
options.pluginArtifactRebuiltAtRef.current.set(grouped.pluginId,1);
let unloading!:Promise<void>;
try {
  await act(async()=>{
    unloading=hook.result.current.uninstallPlugin(grouped.pluginId,undefined,"group");
    const deadline=Promise.withResolvers<never>(), timer=setTimeout(()=>deadline.reject(Error("group unload stayed busy during disposal")),200);
    try { await Promise.race([Promise.all([unloading,groupDisposalStarted.promise]),deadline.promise]); } finally { clearTimeout(timer); }
  });
  assert.deepEqual({
    registered:registryOwner!==undefined,resident:loaded.current.length>0,claimed:options.pluginOpInFlightRef.current.has(grouped.pluginId),
    suppressed:options.suppressedPluginIdsRef.current.has(grouped.pluginId),disposed:groupDisposed,
  },withdrawalCase.afterWithdrawal);
  assert.equal(options.pluginModuleUrlByIdRef.current.has(grouped.pluginId),false);
  assert.equal(options.pluginArtifactRebuiltAtRef.current.has(grouped.pluginId),false);
  options.pluginModuleUrlByIdRef.current.set(grouped.pluginId,withdrawalCase.successor.moduleUrl);
  options.pluginArtifactRebuiltAtRef.current.set(grouped.pluginId,withdrawalCase.successor.rebuiltAt);
} finally {
  finishGroupDisposal.resolve();
  await unloading;
}
await groupDisposalComplete.promise;
assert.equal(options.pluginModuleUrlByIdRef.current.get(grouped.pluginId),withdrawalCase.successor.moduleUrl);
assert.equal(options.pluginArtifactRebuiltAtRef.current.get(grouped.pluginId),withdrawalCase.successor.rebuiltAt);
assert.deepEqual(manualCommitted,[["disposed",retiredEntry],["group-member",undefined]]);
const {closeDirectoryHomeOwnerV1}=await import(base+'🧱️elements/🏛️ShellHost/📇️directory-bootstrap/🟦️.tsx');
const closeFailure=Error('synthetic worker post rejection');
const closedEvents:string[]=[];
const owner={
  opened:true,closed:false,bootstrapEpoch:7,abort:new AbortController(),pending:{},ownsInstance:true,instanceId:3,
  detachInputAbort:()=>closedEvents.push('detached'),
  plugin:{destroyApp:async(instance:number)=>{assert.equal(instance,3);closedEvents.push('destroyed')}},
};
await assert.rejects(closeDirectoryHomeOwnerV1(owner as never,request=>{
  assert.deepEqual(request,{kind:'directory-bootstrap-close',bootstrapEpoch:7});
  closedEvents.push('worker close');throw closeFailure;
}),error=>error===closeFailure);
assert.equal(owner.closed,true);
assert.equal(owner.abort.signal.aborted,true);
assert.equal(owner.pending,null);
await closeDirectoryHomeOwnerV1(owner as never,()=>assert.fail('duplicate close'));
assert.deepEqual(closedEvents,['worker close','detached','destroyed']);
cleanup();console.log('React production reload, unload and directory close passed reservation, busy prerequisite, suppression, cancellation and cleanup rejection checks.');
