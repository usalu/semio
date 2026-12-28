import assert from "node:assert/strict";
import { useLayoutEffect } from "react";
import sourceLayoutCases from "./react-group-source-layout.cases.json";
import overlapCases from "./react-overlapping-unload.cases.json";
import activeWorkCases from "./react-group-active-work.cases.json";
import manualDiscoveryCases from "./react-manual-group-discovery.cases.json";
import retiredGroupDiscoveryCases from "./react-retired-group-discovery.cases.json";
import unobservedSourceCases from "./react-group-unobserved-source.cases.json";
import branchLoadCases from "./react-group-branch-load.cases.json";
import branchWaitCase from "./react-group-branch-wait.cases.json";
import {fileURLToPath} from "node:url";
import {mock} from "bun:test";
import {JSDOM} from "jsdom";
import type { PluginSelectionCurrentV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/candidate-dependencies.ts";
const dom=new JSDOM("<!doctype html><html><body></body></html>",{url:"http://localhost"});
Object.assign(globalThis,{window:dom.window,document:dom.window.document,navigator:dom.window.navigator,HTMLElement:dom.window.HTMLElement,IS_REACT_ACT_ENVIRONMENT:true});
const deps=["../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/🟦️.ts","../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/🧱️lifecycle-state-and-install/🟦️.ts","../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/🔄️reload-and-extension-callbacks/🟦️.ts","../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/⏳️on-demand-activation/🟦️.ts","../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧵️backbone-worker/🔧️plugin-install-state/🔀️operations/🟦️.ts"];
function abs(relative:string){return fileURLToPath(new URL(relative,import.meta.url))}
const {PluginOperationSetV1}=await import(deps[4]);
const loaderPath=abs("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧩️module-loader/🟦️.ts");
const actualLoader=await import(loaderPath);
const busyHandles=new Set<object>();
mock.module(loaderPath,()=>({...actualLoader,pluginHandleHasActiveWorkV1:(handle:object)=>busyHandles.has(handle)}));
const {readFile} = await import("node:fs/promises");
const {default: Ajv} = await import("ajv");
const fixture = JSON.parse(await readFile(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🚪️program-retirement/🛡️suppression.json",import.meta.url),"utf8"));
const schema = JSON.parse(await readFile(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🚪️program-retirement/🛡️suppression.schema.json",import.meta.url),"utf8"));
assert(new Ajv({strict:true}).validate(schema,fixture));
const expected = (id:string) => fixture.cases.find((row:{id:string}) => row.id===id).suppressed;
const calls:string[]=[];
let rejectRetirement=false;
let enforceGroupGuard=false;
let interceptUninstall:undefined|((id:string,signal:AbortSignal|undefined)=>Promise<boolean>);
let onManualPluginUnloaded: undefined|((id:string,retired?:any)=>void);
let interceptBatch: undefined|((current:PluginSelectionCurrentV1)=>Promise<boolean>);
let interceptSingle: undefined|((current:()=>boolean)=>Promise<boolean>);
const batchCalls:string[][]=[];const singleCalls:string[]=[];let batchBlocked:string[]=[];
let install = async (_id:string,_stamp?:number,_signal?:AbortSignal,_options?:unknown) => "loaded";
const loaded={current:[] as any[]};
const operations=new PluginOperationSetV1();
let reads=0;
let listener:(event:{kind:string;pluginId:string;moduleUrl?:string;rebuiltAt?:number})=>void=()=>{};
let holdList:Promise<void>|undefined;
let listFailure=false;
let listedAModule="/a.wasm";
let listB=true;
let privateModule:string|undefined;
let privateSecond:string|undefined;
const source={
 subscribe(callback:typeof listener){listener=callback;return()=>{}},
 async list(){reads++;const rows=[{pluginId:"a",moduleUrl:listedAModule},...listB?[{pluginId:"b",moduleUrl:"/b.wasm"}]:[],...privateModule?[{pluginId:"private",moduleUrl:privateModule}]:[],...privateSecond?[{pluginId:"private-two",moduleUrl:privateSecond}]:[]];await holdList;if(listFailure)throw Error("source unavailable");return rows}
};
const state={
 catalog:{plugins:["a","b"].map(pluginId=>({pluginId,tags:["stdio"],dependsOn:[],activationEvents:[],contributes:[],consumes:[]})),extensions:[],moduleUrl:(id:string)=>"/"+id+".wasm"},
 pluginSource:source,pluginOpInFlightRef:{current:operations},loadedPluginsRef:loaded,
 pluginInstallAbortsRef:{current:new Map()},pluginModuleUrlByIdRef:{current:new Map([["a","/a.wasm"],["b","/b.wasm"]])},sessionRef:{current:null},directoryHomeOwnerRef:{current:null},contributorInstancesRef:{current:new Map()}
};
mock.module(abs(deps[1]),()=>({usePluginLifecycleState:()=>state,usePluginInstallCallbacks:()=>({installPlugin:(...args:any[])=>install(args[0],args[1],args[2],args[3])})}));
mock.module(abs(deps[2]),()=>({useExtensionCallbacks:()=>({}),usePluginReloadCallbacks:(options:{onManualPluginUnloaded?:(id:string,retired?:any)=>void})=>{onManualPluginUnloaded=options.onManualPluginUnloaded;return {reloadPlugin:async(id:string,_stamp:unknown,_signal:unknown,intent:{isSelectionCurrent:()=>boolean})=>{singleCalls.push(id);return !interceptSingle || await interceptSingle(intent.isSelectionCurrent) ? "loaded" : "refused"},reloadPluginGroup:async(ids:string[],_signal:AbortSignal,_progress:unknown,_selected:ReadonlySet<string>,current:()=>boolean)=>{batchCalls.push([...ids]);const eligible=interceptBatch?await interceptBatch(current):true;return {outcome:eligible?"complete":"refused",completed:eligible?ids.length:0,total:ids.length,blocked:batchBlocked}},uninstallPlugin:async(id:string,signal?:AbortSignal,_intent?:string,current?:()=>boolean)=>{calls.push(id);if(interceptUninstall&&!await interceptUninstall(id,signal))return;if(enforceGroupGuard && !current?.())return;loaded.current=loaded.current.filter(program=>program.handle.pluginId!==id);if(rejectRetirement)throw Error("synthetic disposer rejection")}}}}));
mock.module(abs(deps[3]),()=>({useOnDemandActivation:()=>({})}));
const {usePluginLifecycle}=await import(deps[0]);
const {renderHook,act,cleanup}=await import("@testing-library/react");

let onLayout: ((result: ReturnType<typeof usePluginLifecycle>) => void) | undefined;
const hook = renderHook(() => {
  const result = usePluginLifecycle({openDocumentSessionsRef:{current:new Map()}} as never);
  useLayoutEffect(() => { onLayout?.(result); });
  return result;
});
const suppressed=hook.result.current.suppressedPluginIdsRef.current;
suppressed.add("b");
operations.add("a");
let pending:any;
await act(async()=>{pending=hook.result.current.changePluginGroup("stdio","unload");await Promise.resolve()});
assert.equal(suppressed.has("a"),true);
await act(async()=>{hook.result.current.cancelPluginGroup();await pending});
assert.equal(hook.result.current.groupResult?.outcome,"cancelled");
assert.equal(suppressed.has("a"),false);
assert.equal(suppressed.has("b"),true);
assert.deepEqual(calls,[]);
operations.delete("a");

loaded.current=[{handle:{pluginId:"a"},manifest:{pluginId:"a",tags:["stdio"],dependencies:[{pluginId:"withdrawn"}]}}];
await act(async()=>{await hook.result.current.changePluginGroup("stdio","unload")});
assert.deepEqual(calls,["a"]);
assert.equal(hook.result.current.groupResult?.outcome,"complete");
assert.equal(loaded.current.length,0);
assert.deepEqual([...suppressed].sort(),["a","b"]);
suppressed.delete("a");
rejectRetirement=true;
loaded.current=[{handle:{pluginId:"a"},manifest:{pluginId:"a",tags:["new-group"],dependencies:[]}}];
await act(async()=>{await hook.result.current.changePluginGroup("new-group","unload")});
assert.equal(hook.result.current.groupResult?.outcome,"failed");
assert.equal(hook.result.current.groupResult?.completed,1);
assert.equal(loaded.current.length,0);
assert.deepEqual([...suppressed].sort(),["a","b"]);
assert.equal(hook.result.current.retainedGroupEntries.find(entry=>entry.pluginId==="a")?.tags?.[0],"new-group");
rejectRetirement=false;
loaded.current=[...["a","b"].map(pluginId=>({handle:{pluginId},manifest:{pluginId,tags:["batch"],dependencies:[]}}))];
const startReads=reads;
let releaseList!:()=>void;
holdList=new Promise(resolve=>{releaseList=resolve});
await act(async()=>{pending=hook.result.current.changePluginGroup("batch","unload");await Promise.resolve()});
assert.equal(reads-startReads,1);
assert.deepEqual(loaded.current,[],"resident retirement completes while provider discovery still waits");
assert.equal(hook.result.current.groupProgress,null);
assert.equal(hook.result.current.groupRefreshState,"loading");
await act(async()=>{listB=false;listener({kind:"removed",pluginId:"b"});releaseList();await pending});
assert.equal(reads-startReads,2);
assert.equal(hook.result.current.groupResult?.outcome,"complete");
assert.equal(hook.result.current.retainedGroupEntries.some(entry=>entry.pluginId==="b"),false);
assert.equal(hook.result.current.discoveredGroupEntries.some(entry=>entry.pluginId==="b"),false);
listB=true;
const discoveryOracle = new (await import("bun:sqlite")).Database(":memory:");
try {
  const expected = discoveryOracle.query("SELECT ?1 = '/a.wasm' AND NOT ?2 AS retained");
  for (const test of retiredGroupDiscoveryCases) {
    assert.equal(Boolean((expected.get(test.listed, Number(test.withdrawn)) as { retained: number }).retained), test.retained);
    listedAModule = "/a.wasm";
    suppressed.delete("a");
    loaded.current = [{ handle: { pluginId: "a" }, manifest: { pluginId: "a", tags: [test.id], dependencies: [] } }];
    holdList = new Promise(resolve => { releaseList = resolve; });
    const reading = holdList;
    await act(async () => { void hook.result.current.refreshPluginGroups(); });
    await act(async () => { await hook.result.current.changePluginGroup(test.id, "unload"); });
    assert.equal(loaded.current.length, 0, test.id);
    listedAModule = test.listed;
    if (test.id !== "existing-refresh") await act(async () => { listener({ kind: test.withdrawn ? "removed" : "built", pluginId: "a" }); });
    await act(async () => { releaseList(); await reading; });
    assert.equal(hook.result.current.retainedGroupEntries.some(entry => entry.tags?.includes(test.id)), test.retained, test.id);
  }
} finally {
  discoveryOracle.close();
}
listedAModule="/a.wasm";
await act(async()=>{listener({kind:"built",pluginId:"a",moduleUrl:listedAModule});});
const offlineFixture=JSON.parse(await readFile(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🚪️program-retirement/🌐️unload-source.json",import.meta.url),"utf8"));
const offlineSchema=JSON.parse(await readFile(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🚪️program-retirement/🌐️unload-source.schema.json",import.meta.url),"utf8"));assert(new Ajv({strict:true}).validate(offlineSchema,offlineFixture));
const {Database}=await import("bun:sqlite");const db=new Database(":memory:");try{for(const row of offlineFixture.cases){const expected=db.query("select case when ? then 'cancelled' else 'complete' end as outcome, case when ? then 0 else 1 end as retired, case when ? then 0 else 1 end as suppressed").get(row.cancelled?1:0,row.cancelled?1:0,row.cancelled?1:0) as {outcome:string;retired:number;suppressed:number};assert.equal(row.outcome,expected.outcome);assert.equal(Number(row.retired),expected.retired);assert.equal(Number(row.suppressed),expected.suppressed)}}finally{db.close()}
const slow=offlineFixture.cases.find((row:{id:string})=>row.id==="pending");
loaded.current=[{handle:{pluginId:"a"},manifest:{pluginId:"a",tags:["slow"],dependencies:[]}}];
holdList=new Promise(resolve=>{releaseList=resolve});
await act(async()=>{await hook.result.current.changePluginGroup("slow","unload")});
assert.equal(hook.result.current.groupResult?.outcome,slow.outcome);
assert.equal(loaded.current.length===0,slow.retired);
assert.equal(suppressed.has("a"),slow.suppressed);
assert.equal(hook.result.current.groupRefreshState,"loading");
await act(async()=>{releaseList();await holdList;});
assert.equal(hook.result.current.retainedGroupEntries.find(entry=>entry.pluginId==="a")?.tags?.[0],"slow");
listedAModule="/a-new.wasm";
await act(async()=>{await hook.result.current.refreshPluginGroups()});
assert(!hook.result.current.retainedGroupEntries.some(entry=>entry.pluginId==="a"));
assert.equal(hook.result.current.discoveredGroupEntries.find(entry=>entry.pluginId==="a")?.moduleUrl,listedAModule);
listedAModule="/a.wasm";
const offline=offlineFixture.cases.find((row:{id:string})=>row.id==="offline");
holdList=undefined;listFailure=true;suppressed.delete("a");loaded.current=[{handle:{pluginId:"a"},manifest:{pluginId:"a",tags:["offline"],dependencies:[]}}];
await act(async()=>{await hook.result.current.changePluginGroup("offline","unload")});
assert.equal(hook.result.current.groupResult?.outcome,offline.outcome);assert.equal(loaded.current.length===0,offline.retired);assert.equal(suppressed.has("a"),offline.suppressed);
const cancelled=offlineFixture.cases.find((row:{id:string})=>row.id==="cancelled");
suppressed.delete("a");loaded.current=[{handle:{pluginId:"a"},manifest:{pluginId:"a",tags:["offline"],dependencies:[]}}];
operations.add("a");
await act(async()=>{pending=hook.result.current.changePluginGroup("offline","unload");await Promise.resolve()});
await act(async()=>{hook.result.current.cancelPluginGroup();await pending});
operations.delete("a");
assert.equal(hook.result.current.groupResult?.outcome,cancelled.outcome);assert.equal(loaded.current.length===0,cancelled.retired);assert.equal(suppressed.has("a"),cancelled.suppressed);
listFailure=false;holdList=undefined;
loaded.current=[{handle:{pluginId:"a"},manifest:{pluginId:"a",tags:["source-change"],dependencies:[]}}];
suppressed.delete("a");
const beforeSourceChange=calls.length;
operations.add("a");
await act(async()=>{pending=hook.result.current.changePluginGroup("source-change","unload");await Promise.resolve()});
assert.equal(suppressed.has("a"),true);
state.pluginSource={...source,list:async()=>[]};
await act(async()=>{hook.rerender()});
await act(async()=>{await pending});
assert.equal(hook.result.current.groupResult,null);
assert.equal(hook.result.current.retainedGroupEntries.length,0);
assert.equal(suppressed.has("a"),false);
assert.equal(calls.length,beforeSourceChange);
operations.delete("a");
state.pluginSource=source;
loaded.current=[]; suppressed.add("a"); suppressed.add("b");
await act(async()=>hook.rerender());
let releaseInstall!:()=>void; const heldInstall=new Promise<void>(resolve=>{releaseInstall=resolve});
install=async (_id,_stamp,signal)=>{ await heldInstall; return signal?.aborted ? "failed" : "loaded" };
await act(async()=>{pending=hook.result.current.changePluginGroup("stdio","load");await Promise.resolve()});
assert.deepEqual([...suppressed].sort(),expected("pending"),"load must retain suppression while admission is pending");
await act(async()=>{hook.result.current.cancelPluginGroup();releaseInstall();await pending});
assert.deepEqual([...suppressed].sort(),expected("cancelled"),"cancelled group must not unsuppress unadmitted members");
install=async()=>"failed";
await act(async()=>{await hook.result.current.changePluginGroup("stdio","load")});
assert.deepEqual([...suppressed].sort(),expected("failed"),"failed group must not unsuppress members");
suppressed.delete("a");suppressed.delete("b");loaded.current=[...["a","b"].map(pluginId=>({handle:{pluginId},manifest:{pluginId,tags:["cancel-admission"],dependencies:[]}}))];
let admissionStarted!:()=>void;const admission=new Promise<void>(yes=>{admissionStarted=yes});
interceptUninstall=async(_id,signal)=>{assert(signal);admissionStarted();await new Promise<void>(yes=>signal.addEventListener("abort",()=>yes(),{once:true}));return false};
await act(async()=>{pending=hook.result.current.changePluginGroup("cancel-admission","unload");await admission});await act(async()=>{hook.result.current.cancelPluginGroup();await pending});
assert.equal(hook.result.current.groupResult?.outcome,"cancelled");assert.equal(hook.result.current.groupResult?.completed,0);assert.equal(loaded.current.length,2);assert.equal(suppressed.has("a"),false);assert.equal(suppressed.has("b"),false);
interceptUninstall=undefined;
suppressed.delete("a");suppressed.delete("b");loaded.current=[...["a","b"].map(pluginId=>({handle:{pluginId},manifest:{pluginId,tags:["cancel-commit"],dependencies:[]}}))];
let retireStarted!:()=>void,retireResume!:()=>void,retiringId="";const retiring=new Promise<void>(yes=>{retireStarted=yes}),retireWait=new Promise<void>(yes=>{retireResume=yes});
interceptUninstall=async(id,signal)=>{assert(signal);retiringId=id;retireStarted();await retireWait;return true};
await act(async()=>{pending=hook.result.current.changePluginGroup("cancel-commit","unload");await retiring});
await act(async()=>{hook.result.current.cancelPluginGroup();retireResume();await pending});
assert.equal(hook.result.current.groupResult?.outcome,"cancelled");assert.equal(hook.result.current.groupResult?.completed,1);assert.equal(loaded.current.some(row=>row.handle.pluginId===retiringId),false);assert.equal(suppressed.has(retiringId),true);assert.equal(loaded.current.length,1);
assert(hook.result.current.retainedGroupEntries.some(entry => entry.pluginId === retiringId && entry.tags?.includes("cancel-commit")));
interceptUninstall=undefined;
suppressed.delete("a");suppressed.delete("b");loaded.current=[...["a","b"].map(pluginId=>({handle:{pluginId},manifest:{pluginId,tags:["cancel-dispose"],dependencies:[]}}))];
let failingStarted!:()=>void,failingResume!:()=>void;const failing=new Promise<void>(yes=>{failingStarted=yes}),failingWait=new Promise<void>(yes=>{failingResume=yes});rejectRetirement=true;
interceptUninstall=async(id,signal)=>{assert(signal);retiringId=id;failingStarted();await failingWait;return true};
await act(async()=>{pending=hook.result.current.changePluginGroup("cancel-dispose","unload");await failing});await act(async()=>{hook.result.current.cancelPluginGroup();failingResume();await pending});
assert.equal(hook.result.current.groupResult?.outcome,"failed");assert.equal(hook.result.current.groupResult?.completed,1);assert.equal(loaded.current.some(row=>row.handle.pluginId===retiringId),false);assert.equal(suppressed.has(retiringId),true);assert.equal(loaded.current.length,1);
assert(hook.result.current.retainedGroupEntries.some(entry => entry.pluginId === retiringId && entry.tags?.includes("cancel-dispose")));
interceptUninstall=undefined;rejectRetirement=false;
loaded.current=[...(["a","b"].map(pluginId=>({handle:{pluginId},manifest:{pluginId,tags:["stdio"],dependencies:[]}})))];
batchBlocked=["a"];await act(async()=>{await hook.result.current.changePluginGroup("stdio","reload")});
assert.deepEqual(batchCalls,[["a","b"]]);assert.equal(hook.result.current.groupResult?.outcome,"complete");assert.deepEqual(hook.result.current.groupResult?.blocked,["a"]);
loaded.current=[{handle:{pluginId:"a"},manifest:{pluginId:"a",tags:["single"],dependencies:[]}}];
await act(async()=>{await hook.result.current.changePluginGroup("single","reload")});
assert.deepEqual(singleCalls,[]);assert.deepEqual(batchCalls,[["a","b"],["a"]]);assert.equal(hook.result.current.groupResult?.outcome,"complete");
const catalogPluginId="catalog-only-fixture";
batchBlocked=[];loaded.current=[{handle:{pluginId:catalogPluginId},manifest:{pluginId:catalogPluginId,tags:["catalog-only"],dependencies:[]},catalogModule:{}}];
const previousCatalog=state.catalog;state.catalog={...state.catalog,plugins:[...state.catalog.plugins,{...state.catalog.plugins[0],pluginId:catalogPluginId,tags:["catalog-only"]}]};
await act(async()=>hook.rerender());
await act(async()=>{await hook.result.current.changePluginGroup("catalog-only","reload")});
assert.deepEqual(singleCalls,[catalogPluginId]);assert.equal(batchCalls.length,2);assert.equal(hook.result.current.groupResult?.outcome,"complete");
const catalogHandle=loaded.current[0]!.handle;busyHandles.add(catalogHandle);
await act(async()=>{await hook.result.current.changePluginGroup("catalog-only","reload")});
assert.deepEqual(singleCalls,[catalogPluginId]);assert.deepEqual(hook.result.current.groupResult?.blocked,[catalogPluginId]);busyHandles.clear();
let catalogEntered!:()=>void,catalogResume!:()=>void;const catalogStarted=new Promise<void>(resolve=>{catalogEntered=resolve}),catalogHeld=new Promise<void>(resolve=>{catalogResume=resolve});
interceptSingle=async current=>{assert(current());catalogEntered();await catalogHeld;return current()};
await act(async()=>{pending=hook.result.current.changePluginGroup("catalog-only","reload");await catalogStarted});
await act(async()=>{busyHandles.add(catalogHandle);catalogResume();await pending});
assert.equal(hook.result.current.groupResult?.outcome,"refused");busyHandles.clear();interceptSingle=undefined;
state.catalog=previousCatalog;await act(async()=>hook.rerender());
loaded.current=["a","b"].map(pluginId=>({handle:{pluginId},manifest:{pluginId,tags:["stdio"],dependencies:[]}}));
let staging!:()=>void, resumeBatch!:()=>void;
const staged=new Promise<void>(resolve=>{staging=resolve});
const heldBatch=new Promise<void>(resolve=>{resumeBatch=resolve});
interceptBatch=async current=>{
  assert.equal(current(),true);
  staging();
  await heldBatch;
  assert.equal(current(),false);
  return current();
};
await act(async()=>{pending=hook.result.current.changePluginGroup("stdio","reload");await staged});
state.catalog={...state.catalog,plugins:[...state.catalog.plugins,{...state.catalog.plugins[0],pluginId:"c"}]};
await act(async()=>hook.rerender());
await act(async()=>{resumeBatch(); await pending});
assert.equal(hook.result.current.groupResult?.outcome,"refused");
assert.equal(hook.result.current.groupResult?.completed,0);

const overlapDb=new Database(":memory:");
const committed=overlapDb.query("SELECT ?1='manual' AS suppressed");
for (const test of overlapCases) {
  assert.equal(Boolean((committed.get(test.origin) as {suppressed:number}).suppressed),test.suppressed,test.name);
  suppressed.delete("a");
  loaded.current=[{handle:{pluginId:"a"},manifest:{pluginId:"a",tags:["overlap"],dependencies:[]}}];
  operations.add("a");
  await act(async()=>{pending=hook.result.current.changePluginGroup("overlap","unload");await Promise.resolve()});
  assert.equal(suppressed.has("a"),true,test.name);
  await act(async()=>{
    loaded.current=[];
    if (test.origin==="manual") {
      suppressed.add("a");
      onManualPluginUnloaded?.("a");
    }
    hook.result.current.cancelPluginGroup();
    operations.delete("a");
    await pending;
  });
  assert.equal(hook.result.current.groupResult?.outcome,"cancelled",test.name);
  assert.equal(suppressed.has("a"),test.suppressed,test.name);
}
const authorised=overlapDb.query("SELECT ?1=?2 AND NOT ?3 AS retained");
for (const test of manualDiscoveryCases) {
  assert.equal(Boolean((authorised.get(test.listed,"/private.wasm",Number(test.withdrawn)) as {retained:number}).retained),test.retain,test.name);
  privateModule=test.listed;
  if (privateModule) await act(async()=>{listener({kind:"built",pluginId:"private",moduleUrl:privateModule});});
  const retired={handle:{pluginId:"private"},manifest:{pluginId:"private",tags:["private-group"],dependencies:[]}};
  state.pluginModuleUrlByIdRef.current.set("private","/private.wasm");
  let release!:()=>void;
  holdList=new Promise<void>(resolve=>{release=resolve});
  await act(async()=>{onManualPluginUnloaded?.("private",retired);await Promise.resolve()});
  if (test.withdrawn) await act(async()=>listener({kind:"removed",pluginId:"private"}));
  await act(async()=>{release();await holdList;});
  holdList=undefined;
  const entry=hook.result.current.retainedGroupEntries.find((row:{pluginId:string})=>row.pluginId==="private");
  assert.equal(Boolean(entry),test.retain,test.name);
  if(entry) {
    assert.deepEqual(entry.tags,["private-group"],test.name);
    const selected:string[]=[];
    install=async id=>{selected.push(id);return "loaded"};
    await act(async()=>{await hook.result.current.changePluginGroup("private-group","load")});
    assert.deepEqual(selected,["private"],test.name);
  }
  await act(async()=>listener({kind:"removed",pluginId:"private"}));
}
privateModule="/private.wasm";
privateSecond="/private-two.wasm";
await act(async()=>{listener({kind:"built",pluginId:"private",moduleUrl:privateModule});});
state.pluginModuleUrlByIdRef.current.set("private-two",privateSecond);
const beforeManualBatch=reads;
await act(async()=>{
  for (const id of ["private","private-two"]) onManualPluginUnloaded?.(id,{handle:{pluginId:id},manifest:{pluginId:id,tags:["private-group"],dependencies:[]}});
});
assert.equal(reads-beforeManualBatch,1);
assert.deepEqual(hook.result.current.retainedGroupEntries.filter(entry => entry.tags?.includes("private-group")).map(entry => entry.pluginId).sort(),["private","private-two"]);
{
 const oracle=new Database(":memory:");
 const safe=oracle.query("WITH RECURSIVE edges(owner,dep) AS (SELECT owners.key, deps.value FROM json_each(?2) owners, json_each(owners.value) deps), protected(id) AS (SELECT value FROM json_each(?1) UNION SELECT edges.dep FROM protected JOIN edges ON edges.owner=protected.id) SELECT value AS id FROM json_each(?3) WHERE value NOT IN (SELECT id FROM protected) ORDER BY value");
 for(const row of activeWorkCases){
  suppressed.delete("a");suppressed.delete("b");calls.length=0;batchCalls.length=0;singleCalls.length=0;busyHandles.clear();
  const a={pluginId:"a"},b={pluginId:"b"};
  loaded.current=[{handle:a,manifest:{pluginId:"a",tags:["active-work"],dependencies:(row.dependencies as Record<string,string[]>).a?.map(pluginId=>({pluginId}))??[]}},{handle:b,manifest:{pluginId:"b",tags:["active-work"],dependencies:[]}}];
  busyHandles.add(a);
  const action=row.name==="single protected reload"?"reload":"unload";
  if(action==="reload")loaded.current=[loaded.current[0]];
  await act(async()=>{await hook.result.current.changePluginGroup("active-work",action)});
  assert.deepEqual(hook.result.current.groupResult?.blocked,row.expectedBlocked,row.name);
  assert.deepEqual(calls,row.expectedRetired,row.name);
  const selected=row.name==="single protected reload"?["a"]:["a","b"];
  assert.deepEqual((safe.all(JSON.stringify(row.active),JSON.stringify(row.dependencies),JSON.stringify(selected)) as {id:string}[]).map(x=>x.id),row.expectedRetired,row.name);
  assert(!suppressed.has("a"),row.name);
 }
 oracle.close();busyHandles.clear();calls.length=0;batchCalls.length=0;singleCalls.length=0;
}
{
 suppressed.delete("a");suppressed.delete("b");calls.length=0;
 const a={pluginId:"a"};loaded.current=[{handle:a,manifest:{pluginId:"a",tags:["late-busy"],dependencies:[]}}];
 let entered!:()=>void,resume!:()=>void;const started=new Promise<void>(resolve=>{entered=resolve}),held=new Promise<void>(resolve=>{resume=resolve});
 enforceGroupGuard=true;interceptUninstall=async()=>{entered();await held;return true};
 await act(async()=>{pending=hook.result.current.changePluginGroup("late-busy","unload");await started});
 await act(async()=>{busyHandles.add(a);resume();await pending});
 assert.equal(hook.result.current.groupResult?.outcome,"refused");assert.equal(loaded.current[0]?.handle,a);assert.equal(suppressed.has("a"),false);
 busyHandles.clear();enforceGroupGuard=false;interceptUninstall=undefined;calls.length=0;
}
{
  suppressed.delete("a");
  loaded.current = [{ handle:{pluginId:"a"}, manifest:{pluginId:"a",tags:["source-rotation"],dependencies:[]} }];
  const original = listedAModule;
  await act(async () => { await hook.result.current.refreshPluginGroups(); });
  const entered = Promise.withResolvers<void>(), finish = Promise.withResolvers<void>();
  interceptBatch = async current => {
    assert.equal(current(), true);
    entered.resolve();
    await finish.promise;
    return current(["a"], new Map([["a", { moduleUrl: original, tags: ["source-rotation"] }]]));
  };
  await act(async () => { pending = hook.result.current.changePluginGroup("source-rotation", "reload"); await entered.promise; });
  listedAModule = "/a-replacement.wasm";
  await act(async () => {
    listener({ kind:"built", pluginId:"a" });
    await Promise.resolve();
  });
  assert.equal(hook.result.current.discoveredGroupEntries.find(entry=>entry.pluginId==="a")?.moduleUrl, listedAModule);
  await act(async () => { finish.resolve(); await pending; });
  assert.equal(hook.result.current.groupResult?.outcome, "refused");
  assert.equal(hook.result.current.groupResult?.completed, 0);
  interceptBatch = undefined;
  listedAModule = original;
}
for (const row of unobservedSourceCases) {
  suppressed.delete("a");
  loaded.current = [{ handle: { pluginId: "a" }, manifest: { pluginId: "a", tags: ["pending-source"], dependencies: [] } }];
  listB = true;
  await act(async () => { listener({ kind: "built", pluginId: "a", moduleUrl: listedAModule }); listener({ kind: "built", pluginId: "b", moduleUrl: "/b.wasm" }); });
  await act(async () => { await hook.result.current.refreshPluginGroups(); });
  const entered = Promise.withResolvers<void>(), finish = Promise.withResolvers<void>(), listing = Promise.withResolvers<void>();
  const oracle = overlapDb.query("SELECT CASE WHEN ?1 = ?2 AND (?3 = 'removed' OR ?4 IS NULL OR ?4 <> ?5 OR NOT ?6) THEN 'refused' ELSE 'complete' END AS outcome");
  const acquired = "acquiredUrl" in row
    ? { moduleUrl: row.acquiredUrl, tags: row.tags }
    : { moduleUrl: row.candidate === "a" ? listedAModule : "/b.wasm", tags: ["pending-source"] };
  interceptBatch = async current => {
    entered.resolve();
    await finish.promise;
    return current([row.candidate], new Map([[row.candidate, acquired]]));
  };
  await act(async () => { pending = hook.result.current.changePluginGroup("pending-source", "reload"); await entered.promise; });
  holdList = listing.promise;
  const newUrl = `/${row.announced}-different.wasm`;
  await act(async () => { listener({ kind: row.event, pluginId: row.announced, moduleUrl: row.event === "built" ? newUrl : undefined }); finish.resolve(); await pending; });
  assert.equal(hook.result.current.groupRefreshState, "loading", row.id);
  assert.equal(hook.result.current.groupResult?.outcome, row.outcome, row.id);
  assert.equal((oracle.get(row.announced, row.candidate, row.event, acquired?.moduleUrl ?? null, newUrl, Number(acquired?.tags.includes("pending-source") ?? false)) as { outcome: string }).outcome, row.outcome, row.id);
  await act(async () => { listing.resolve(); await listing.promise; });
  holdList = undefined;
  interceptBatch = undefined;
  if (row.event === "removed") assert(!hook.result.current.discoveredGroupEntries.some(entry => entry.pluginId === row.announced), row.id);
}
const sourceTenureCases = await Bun.file(new URL("react-group-source-tenure.cases.json", import.meta.url)).json();
const sourceTenureOracle = overlapDb.query("SELECT CASE WHEN ?1 = 'a' OR ?1 = ?2 THEN 'refused' ELSE 'complete' END AS outcome");
for (const row of sourceTenureCases) {
  loaded.current = [{ handle: { pluginId: "a" }, manifest: { pluginId: "a", tags: ["source-tenure"], dependencies: [] } }];
  const modules = new Map([["a", listedAModule], ["b", "/b.wasm"]]);
  await act(async () => { await hook.result.current.refreshPluginGroups(); });
  const entered = Promise.withResolvers<void>(), finish = Promise.withResolvers<void>();
  interceptBatch = async current => {
    entered.resolve();
    await finish.promise;
    return current([row.candidate], new Map([[row.candidate, { moduleUrl: modules.get(row.candidate)!, tags: ["source-tenure"] }]]));
  };
  await act(async () => { pending = hook.result.current.changePluginGroup("source-tenure", "reload"); await entered.promise; });
  await act(async () => {
    listener({ kind: "removed", pluginId: row.withdrawn });
    listener({ kind: "built", pluginId: row.withdrawn, moduleUrl: modules.get(row.withdrawn) });
    await Promise.resolve();
  });
  assert.equal(hook.result.current.discoveredGroupEntries.find(entry => entry.pluginId === row.withdrawn)?.moduleUrl, modules.get(row.withdrawn), row.id);
  await act(async () => { finish.resolve(); await pending; });
  assert.equal(hook.result.current.groupResult?.outcome, row.outcome, row.id);
  assert.equal((sourceTenureOracle.get(row.withdrawn, row.candidate) as { outcome: string }).outcome, row.outcome, row.id);
  interceptBatch = undefined;
  await act(async () => { await hook.result.current.changePluginGroup("source-tenure", "reload"); });
  assert.equal(hook.result.current.groupResult?.outcome, "complete", row.id);
}
const sourceBuildCases = await Bun.file(new URL("react-group-source-builds.cases.json", import.meta.url)).json();
const sourceBuildOracle = overlapDb.query("SELECT CASE WHEN (?1 = 'a' OR ?1 = ?2) AND ?4 > coalesce(?3, -1) THEN 'refused' ELSE 'complete' END AS outcome");
for (const row of sourceBuildCases) {
  loaded.current = [{ handle: { pluginId: "a" }, manifest: { pluginId: "a", tags: ["source-build"], dependencies: [] } }];
  await act(async () => { await hook.result.current.refreshPluginGroups(); });
  const entered = Promise.withResolvers<void>(), finish = Promise.withResolvers<void>();
  interceptBatch = async current => {
    entered.resolve();
    await finish.promise;
    return current([row.candidate], new Map([[row.candidate, {
      moduleUrl: row.candidate === "a" ? listedAModule : "/b.wasm", tags: ["source-build"], sourceRebuiltAt: row.observed,
    }]]));
  };
  await act(async () => { pending = hook.result.current.changePluginGroup("source-build", "reload"); await entered.promise; });
  await act(async () => {
    listener({ kind: "built", pluginId: row.announced, rebuiltAt: row.build, moduleUrl: row.withUrl ? (row.announced === "a" ? listedAModule : "/b.wasm") : undefined });
    await Promise.resolve();
  });
  await act(async () => { finish.resolve(); await pending; });
  assert.equal(hook.result.current.groupResult?.outcome, row.outcome, row.id);
  assert.equal((sourceBuildOracle.get(row.announced, row.candidate, row.observed, row.build) as { outcome: string }).outcome, row.outcome, row.id);
  interceptBatch = undefined;
}
const branchOracle = overlapDb.query(`
  WITH RECURSIVE
    nodes AS (SELECT value ->> 'id' AS id, value ->> 'selected' AS selected, value -> 'dependencies' AS dependencies FROM json_each(?1)),
    edges AS (SELECT nodes.id AS owner, child.value AS dependency FROM nodes, json_each(nodes.dependencies) AS child),
    reach(owner, dependency) AS (SELECT owner, dependency FROM edges UNION SELECT reach.owner, edges.dependency FROM reach JOIN edges ON reach.dependency = edges.owner),
    denied AS (
      SELECT id FROM nodes WHERE id IN (SELECT value FROM json_each(?3)) OR (NOT selected AND id IN (SELECT value FROM json_each(?2)))
      UNION SELECT dependency FROM edges WHERE dependency NOT IN (SELECT id FROM nodes)
      UNION SELECT owner FROM reach WHERE owner = dependency
    )
  SELECT nodes.id FROM nodes WHERE selected AND id NOT IN (SELECT id FROM denied)
      AND id NOT IN (SELECT owner FROM reach WHERE dependency IN (SELECT id FROM denied))
  ORDER BY nodes.id
`);
for (const row of branchLoadCases) {
  state.catalog = { ...state.catalog, plugins: row.nodes.map(node => ({ pluginId: node.id, tags: node.selected ? ["branch-load"] : [], dependsOn: node.dependencies, activationEvents: [], contributes: [], consumes: [] })) };
  loaded.current = [];
  suppressed.clear();
  for (const id of row.suppressed) suppressed.add(id);
  const attempted: string[] = [];
  install = async id => { attempted.push(id); return row.failed.includes(id) ? "failed" : "loaded"; };
  await act(async () => { hook.rerender(); });
  await act(async () => { await hook.result.current.changePluginGroup("branch-load", "load"); });
  assert.deepEqual(attempted, row.calls, row.id);
  const settled = attempted.filter(id => !row.failed.includes(id)).sort();
  assert.deepEqual(settled, row.loaded, row.id);
  assert.deepEqual(settled, branchOracle.all(JSON.stringify(row.nodes), JSON.stringify(row.suppressed), JSON.stringify(row.failed)).map(entry => (entry as { id: string }).id), row.id);
  assert.equal(hook.result.current.groupResult?.outcome, row.outcome, row.id);
  assert.equal(hook.result.current.groupResult?.completed, row.loaded.length, row.id);
}
{
  const { tag, busy, independent, completedWhileWaiting, retainedWhileWaiting, finalOutcome } = branchWaitCase;
  const independentSettled = Promise.withResolvers<void>();
  const retired: string[] = [];
  loaded.current = [busy, independent].map(pluginId => ({ handle: { pluginId }, manifest: { pluginId, tags: [tag], dependencies: [] } }));
  operations.add(busy);
  interceptUninstall = async id => { retired.push(id); if (id === independent) independentSettled.resolve(); return true; };
  let timer: ReturnType<typeof setTimeout> | undefined;
  try {
    await act(async () => {
      pending = hook.result.current.changePluginGroup(tag, "unload");
      const deadline = new Promise<never>((_, reject) => { timer = setTimeout(() => reject(new Error("Independent unload remained queued")), 500); });
      await Promise.race([independentSettled.promise, deadline]);
    });
    const remaining = loaded.current.map(entry => entry.handle.pluginId);
    const oracle = overlapDb.query("SELECT ?1 AS retained, count(*) AS completed FROM json_each(?2) WHERE value <> ?1");
    const expected = oracle.get(busy, JSON.stringify([busy, independent])) as { retained: string; completed: number };
    assert.deepEqual(remaining, retainedWhileWaiting);
    assert.deepEqual(remaining, [expected.retained]);
    assert.equal(hook.result.current.groupProgress?.completed, completedWhileWaiting);
    assert.equal(retired.length, expected.completed);
  } finally {
    clearTimeout(timer);
    await act(async () => { operations.delete(busy); await pending; });
    interceptUninstall = undefined;
  }
  assert.equal(hook.result.current.groupResult?.outcome, finalOutcome);
  assert.deepEqual(retired, [independent, busy]);
}
const dormantCases = await Bun.file(new URL("react-group-dormant-retirement.cases.json", import.meta.url)).json();
const dormantOracle = overlapDb.query(`WITH RECURSIVE
  nodes AS (SELECT value ->> 'id' AS id, value ->> 'selected' AS selected, value -> 'deps' AS deps FROM json_each(?1)),
  edges(owner, dependency) AS (SELECT nodes.id, dependency.value FROM nodes, json_each(nodes.deps) dependency),
  held(id) AS (SELECT id FROM nodes WHERE NOT selected AND id IN (SELECT value FROM json_each(?2))
    UNION SELECT dependency FROM held JOIN edges ON edges.owner = held.id)
  SELECT nodes.id FROM nodes WHERE selected AND id NOT IN held AND id NOT IN (SELECT value FROM json_each(?3)) ORDER BY id`);
for (const row of dormantCases) {
  state.catalog = { ...state.catalog, plugins: row.nodes.map(node => ({ pluginId: node.id, tags: node.selected ? ["dormant-retirement"] : [], dependsOn: node.deps, activationEvents: [], contributes: [], consumes: [] })) };
  loaded.current = row.nodes.filter(node => row.residents.includes(node.id)).map(node => ({
    handle: { pluginId: node.id },
    manifest: { pluginId: node.id, tags: node.selected ? ["dormant-retirement"] : [], dependencies: node.deps.map(pluginId => ({ pluginId })) },
  }));
  suppressed.clear();
  interceptUninstall = async id => !row.refuses.includes(id);
  await act(async () => { hook.rerender(); });
  await act(async () => { await hook.result.current.changePluginGroup("dormant-retirement", "unload"); });
  const actual = [...suppressed].sort();
  assert.deepEqual(actual, row.suppressed, row.name);
  assert.deepEqual(actual, dormantOracle.all(JSON.stringify(row.nodes), JSON.stringify(row.residents), JSON.stringify(row.refuses)).map(entry => (entry as { id: string }).id), row.name);
  assert.deepEqual(loaded.current.map(entry => entry.handle.pluginId).sort(), row.retained, row.name);
  assert.deepEqual(hook.result.current.groupResult?.blocked, row.blocked, row.name);
  assert.equal(hook.result.current.groupResult?.completed, row.completed, row.name);
  interceptUninstall = undefined;
}
overlapDb.close();
const sourceLayoutDb = new (await import("bun:sqlite")).Database(":memory:");
try {
  const expected = sourceLayoutDb.query("SELECT CASE WHEN ?1 THEN json_array(?2) ELSE json_array() END AS selected");
  for (const fixture of sourceLayoutCases) {
    const calls: string[] = [];
    const entry = {pluginId:fixture.pluginId,moduleUrl:"/"+fixture.pluginId+".wasm",tags:[fixture.tag]};
    const sourceBefore = {...source,list:async()=>fixture.availableBefore?[entry]:[]};
    state.pluginSource = sourceBefore;
    loaded.current = [];
    install = async id => { calls.push(id); return "loaded"; };
    await act(async () => { hook.rerender(); });
    await act(async () => { await hook.result.current.refreshPluginGroups(); });
    assert.equal(hook.result.current.discoveredGroupEntries.some(row=>row.pluginId===fixture.pluginId), fixture.availableBefore);
    let operation: Promise<unknown> | undefined;
    onLayout = result => {
      onLayout = undefined;
      operation = result.changePluginGroup(fixture.tag, "load");
    };
    state.pluginSource = {...source,list:async()=>fixture.availableAfter?[entry]:[]};
    await act(async () => { hook.rerender(); });
    await act(async () => { await operation; });
    const row = expected.get(Number(fixture.availableAfter), fixture.pluginId) as {selected: string};
    assert.deepEqual(calls, JSON.parse(row.selected), "A replacement source must own every selected group row");
    const started = Promise.withResolvers<void>();
    const finish = Promise.withResolvers<void>();
    let priorOperation: Promise<unknown> | undefined;
    install = async () => { started.resolve(); await finish.promise; return "loaded"; };
    await act(async () => { state.pluginSource = sourceBefore; hook.rerender(); });
    await act(async () => { await hook.result.current.refreshPluginGroups(); });
    await act(async () => {
      priorOperation = hook.result.current.changePluginGroup(fixture.tag, "load");
      await started.promise;
    });
    const replaced = state.pluginSource;
    await act(async () => { state.pluginSource = {...replaced,list:async()=>[]}; hook.rerender(); });
    await act(async () => { state.pluginSource = replaced; hook.rerender(); });
    await act(async () => { finish.resolve(); await priorOperation; });
    assert.equal(hook.result.current.groupResult, null, "Reusing a source must not publish the prior tenure's result");
  }
} finally { sourceLayoutDb.close(); }
cleanup();
console.log("Passed React group retirement, source replacement, membership, and overlapping unload checks");


