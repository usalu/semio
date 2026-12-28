import cases from "./react-group-membership.cases.json";
import concurrentCases from "./react-group-concurrent-residents.cases.json";
import detachedCase from "./react-group-detached-retirement.cases.json";
import stageIsolationCases from "./react-group-stage-isolation.cases.json";
import graphIsolationCase from "./react-group-graph-isolation.cases.json";
import admissionIsolationCases from "./react-group-admission-isolation.cases.json";
import candidateCancelCase from "./react-group-candidate-cancel.cases.json";
import { Database } from "bun:sqlite";
import assert from "node:assert/strict";
import {mock} from "bun:test";
import {JSDOM} from "jsdom";
import {ActivationRegistry} from "@semio-tech/framework";
import {PluginOperationSetV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/../🧵️backbone-worker/🔧️plugin-install-state/🔀️operations/🟦️.ts";
const dom=new JSDOM("<!doctype html><html><body></body></html>",{url:"http://localhost"});Object.assign(globalThis,{window:dom.window,document:dom.window.document,navigator:dom.window.navigator,HTMLElement:dom.window.HTMLElement,IS_REACT_ACT_ENVIRONMENT:true});
const makeRegistry=()=>new ActivationRegistry({shardClient:{} as never,defaultBudget:{fuel:1,wallMs:1,memoryBytes:1,uiNodes:1,mailboxLen:1,maxEffects:1,maxPatchBytes:1,maxFrames:1},maxResidentActors:1});
let registry=makeRegistry();let disposed:string[]=[];let preparedDisposed:string[]=[];let predecessor=new Map<object,any>();
const failedStages=new Set<string>();
const stagedDependencies = new Map<string, { pluginId: string; version: string }[]>();
let heldCandidateCleanup: undefined | (() => Promise<void>);
const entry=(pluginId:string,version:string)=>({pluginId,moduleUrl:version,caps:[]});const handle=(pluginId:string,version:string,dependency?:string)=>({pluginId,manifest:{pluginId,version,apps:[],dependencies:dependency?[{pluginId:"b",version:dependency}]:[]},dispose:async()=>{disposed.push(pluginId)}});
mock.module("/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/🔄️reload-and-extension-callbacks/staged-replacement.ts",()=>({stagePluginReplacementV1:async(_source:any,id:string)=>{if(failedStages.has(id))throw Error("fixture stage refused");const next=handle(id,"2.0.0",id==="a"?"=2.0.0":undefined);next.manifest.dependencies=stagedDependencies.get(id)??next.manifest.dependencies;return {handle:next,acquired:{moduleUrl:id+"2",rebuiltAt:2},dispose:async()=>{if(id==="b" && heldCandidateCleanup) await heldCandidateCleanup();preparedDisposed.push(id)}}},captureStagedPluginReplacementBatchV1:(stages:any[],old:any[])=>{const changes=stages.map((s,i)=>({entry:entry(s.handle.pluginId,"2.0.0"),expected:predecessor.get(old[i])}));return {publish:()=>{registry.replaceManifests(changes)}}}}));
const activityPath="/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧩️module-loader/🟦️.ts";
const activityModule=await import(activityPath);const busyHandles=new Set<object>();
mock.module(activityPath,()=>({...activityModule,pluginHandleHasActiveWorkV1:(handle:object)=>busyHandles.has(handle)}));
const {usePluginReloadCallbacks}=await import("/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/🔄️reload-and-extension-callbacks/🟦️.ts");const {renderHook,act,cleanup}=await import("@testing-library/react");
function setup(){registry=makeRegistry();disposed=[];preparedDisposed=[];predecessor=new Map();const a=handle("a","1.0.0","=1.0.0"),b=handle("b","1.0.0");for(const x of [a,b]){let e=entry(x.pluginId,"1.0.0");registry.registerManifest(e);predecessor.set(x,e)}const loaded={current:[a,b].map(x=>({handle:x,manifest:x.manifest}))};const actions:any[]=[];const op=new PluginOperationSetV1();let mode="accept";let abort=new AbortController();const core={scope:{storage:new Map()},openDocumentSessionsRef:{current:new Map()},directoryHomeOpeningRef:{current:Promise.resolve()},sealedInstancesRef:{current:{forget:()=>{}}},persistProgramDocumentRef:{current:async()=>{}},admitProgramRetirementRef:{current:async(_owners:any,current:any)=>{if(mode==="cancel"){abort.abort();return null}if(mode==="refuse")return null;return {current,release:()=>{},retire:async()=>true}}}};const options={pluginOpInFlightRef:{current:op},loadedPluginsRef:loaded,installPlugin:async()=>"failed",dispatch:(action:any)=>actions.push(action),pluginSource:{id:"hub"},sessionRef:{current:null},directoryHomeOwnerRef:{current:null},backboneWorkerRef:{current:null},retireDirectoryHomeOwner:async()=>{},core,contributorInstancesRef:{current:new Map()},hostMode:false,suppressedPluginIdsRef:{current:new Set()},pluginModuleUrlByIdRef:{current:new Map()},recordPluginArtifactRebuiltAt:()=>{},establishPrimarySession:async()=>{},primaryPluginId:"host",pluginArtifactRebuiltAtRef:{current:new Map()},catalog:{extensions:[]},uiLocaleRef:{current:"en"},uiTerminologyRef:{current:"default"},extraWindowInstancesRef:{current:[]}};return {loaded,actions,op,options,abort,setMode:(v:string)=>{mode=v}}}
let view=setup();view.options.suppressedPluginIdsRef.current.add("b");let hook=renderHook(()=>usePluginReloadCallbacks(view.options as never));let result:any;const progress:number[][]=[];await act(async()=>{result=await hook.result.current.reloadPluginGroup(["b","a"],view.abort.signal,(completed:number,total:number)=>progress.push([completed,total]),new Set(["b","a"]))});assert.deepEqual(progress,[[0,3],[1,3],[2,3],[3,3]]);assert(!view.options.suppressedPluginIdsRef.current.has("b"));assert.equal(result.outcome,"complete");assert.deepEqual(view.loaded.current.map(x=>x.manifest.version),["2.0.0","2.0.0"]);assert.equal(registry.manifestFor("a")?.moduleUrl,"2.0.0");assert.equal(registry.manifestFor("b")?.moduleUrl,"2.0.0");assert.equal(view.actions.filter(x=>x.type==="REPLACE_LOADED_PLUGINS").length,1);assert.deepEqual(disposed.sort(),["a","b"]);assert.equal(view.op.size,0);cleanup();
for(const mode of ["refuse","cancel"]){view=setup();view.setMode(mode);hook=renderHook(()=>usePluginReloadCallbacks(view.options as never));await act(async()=>{result=await hook.result.current.reloadPluginGroup(["b","a"],view.abort.signal)});assert.equal(result.outcome,mode==="cancel"?"cancelled":"refused");assert.deepEqual(view.loaded.current.map(x=>x.manifest.version),["1.0.0","1.0.0"]);assert.equal(registry.manifestFor("a")?.moduleUrl,"1.0.0");assert.equal(registry.manifestFor("b")?.moduleUrl,"1.0.0");assert.deepEqual(disposed,[]);assert.deepEqual(preparedDisposed.sort(),["a","b"]);assert.equal(view.op.size,0);cleanup()}
for(const scenario of ["primary","contributor","attachment","outside-dependent","stale-manifest","stolen-slot","changed-target"]) {
 view=setup();
 if(scenario==="primary")view.options.primaryPluginId="a";
 if(scenario==="contributor")view.options.contributorInstancesRef.current.set("x",{pluginId:"b"});
 if(scenario==="attachment")view.options.core.openDocumentSessionsRef.current.set("x",{plugin:{pluginId:"a"}});
 if(scenario==="outside-dependent"){const c=handle("c","1.0.0","=1.0.0");view.loaded.current.push({handle:c,manifest:c.manifest});}
 if(scenario==="stale-manifest")view.options.core.admitProgramRetirementRef.current=async(_owners:any,current:any)=>{registry.registerManifest(entry("b","external"));return {current,release:()=>{},retire:async()=>true}};
 if(scenario==="stolen-slot")view.options.core.admitProgramRetirementRef.current=async(_owners:any,current:any)=>{view.op.delete("b");view.op.add("b");return {current,release:()=>{},retire:async()=>true}};
 if(scenario==="changed-target")view.options.core.admitProgramRetirementRef.current=async(_owners:any,current:any)=>{const replacement=handle("b","1.0.0");view.loaded.current[1]={handle:replacement,manifest:replacement.manifest};return {current,release:()=>{},retire:async()=>true}};
 hook=renderHook(()=>usePluginReloadCallbacks(view.options as never));await act(async()=>{result=await hook.result.current.reloadPluginGroup(["b","a"],view.abort.signal)});
 if(scenario==="primary"||scenario==="attachment"){assert.equal(result.outcome,"complete");assert.deepEqual(result.blocked,["a","b"]);}else assert.notEqual(result.outcome,"complete",scenario);assert.equal(view.loaded.current[0]?.manifest.version,"1.0.0",scenario);assert.equal(view.loaded.current[1]?.manifest.version,"1.0.0",scenario);assert.equal(registry.manifestFor("a")?.moduleUrl,"1.0.0",scenario);assert.equal(registry.manifestFor("b")?.moduleUrl,scenario==="stale-manifest"?"external":"1.0.0",scenario);assert.deepEqual(disposed,[],scenario);if(scenario==="stolen-slot")assert(view.op.has("b"));else assert.equal(view.op.size,0,scenario);cleanup();
}
view=setup();view.loaded.current[0]!.manifest.dependencies=[];busyHandles.add(view.loaded.current[0]!.handle);hook=renderHook(()=>usePluginReloadCallbacks(view.options as never));await act(async()=>{result=await hook.result.current.reloadPluginGroup(["b","a"],view.abort.signal)});assert.equal(result.outcome,"complete");assert.deepEqual(result.blocked,["a"]);assert.deepEqual(view.loaded.current.map(x=>x.manifest.version),["1.0.0","2.0.0"]);assert.deepEqual(disposed,["b"]);busyHandles.clear();cleanup();
view=setup();view.options.core.admitProgramRetirementRef.current=async(_owners:any,current:any)=>{busyHandles.add(view.loaded.current[1]!.handle);return {current,release:()=>{},retire:async()=>true}};hook=renderHook(()=>usePluginReloadCallbacks(view.options as never));await act(async()=>{result=await hook.result.current.reloadPluginGroup(["b","a"],view.abort.signal)});assert.equal(result.outcome,"refused");assert.deepEqual(view.loaded.current.map(x=>x.manifest.version),["1.0.0","1.0.0"]);assert.deepEqual(disposed,[]);busyHandles.clear();cleanup();
view=setup();view.options.primaryPluginId="a";view.loaded.current[0]!.manifest.dependencies=[];hook=renderHook(()=>usePluginReloadCallbacks(view.options as never));await act(async()=>{result=await hook.result.current.reloadPluginGroup(["b","a"],view.abort.signal)});assert.equal(result.outcome,"complete");assert.deepEqual(result.blocked,["a"]);assert.deepEqual(view.loaded.current.map(x=>x.manifest.version),["1.0.0","2.0.0"]);assert.deepEqual(disposed,["b"]);assert.equal(registry.manifestFor("a")?.moduleUrl,"1.0.0");assert.equal(registry.manifestFor("b")?.moduleUrl,"2.0.0");cleanup();
view=setup();view.options.suppressedPluginIdsRef.current.add("b");
hook=renderHook(()=>usePluginReloadCallbacks(view.options as never));
await act(async()=>{result=await hook.result.current.reloadPluginGroup(["b","a"],view.abort.signal,undefined,new Set(["a"]))});
assert.equal(result.outcome,"refused");
assert.deepEqual(view.loaded.current.map(x=>x.manifest.version),["1.0.0","1.0.0"]);
assert(view.options.suppressedPluginIdsRef.current.has("b"));
assert.equal(view.op.size,0);
cleanup();

view=setup();view.loaded.current[0]!.manifest.dependencies=[];
view.loaded.current.splice(1,1);
view.options.suppressedPluginIdsRef.current.add("b");
hook=renderHook(()=>usePluginReloadCallbacks(view.options as never));
await act(async()=>{result=await hook.result.current.reloadPluginGroup(["a"],view.abort.signal,undefined,new Set(["a"]))});
assert.equal(result.outcome,"refused");
assert.deepEqual(preparedDisposed,["a"]);
assert.deepEqual(view.loaded.current.map(x=>x.manifest.version),["1.0.0"]);
assert(view.options.suppressedPluginIdsRef.current.has("b"));
assert.equal(view.op.size,0);
cleanup();
console.log("PASS actual reload hook commits coherent inactive lockstep pairs and preserves manually unloaded prerequisites");

const db = new Database(":memory:");
{
  view = setup();
  view.loaded.current[0]!.manifest.dependencies = [];
  stagedDependencies.set("a", [{ pluginId: "shared", version: "=2.0.0" }, { pluginId: "missing", version: "=2.0.0" }]);
  stagedDependencies.set("b", [{ pluginId: "shared", version: "=2.0.0" }]);
  failedStages.add("missing");
  hook = renderHook(() => usePluginReloadCallbacks(view.options as never));
  try {
    await act(async () => { result = await hook.result.current.reloadPluginGroup(["a", "b"], view.abort.signal); });
    const updated = view.loaded.current.filter(owner => owner.manifest.version === "2.0.0").map(owner => owner.handle.pluginId);
    assert.deepEqual(updated, ["b", "shared"]);
    assert.equal(result.outcome, "failed");
    assert.equal(result.completed, 2);
    assert.equal(registry.manifestFor("a")?.moduleUrl, "1.0.0");
    assert.equal(registry.manifestFor("b")?.moduleUrl, "2.0.0");
    assert.equal(registry.manifestFor("shared")?.moduleUrl, "2.0.0");
  } finally { stagedDependencies.clear(); failedStages.clear(); cleanup(); }
}
{
  view = setup();
  view.loaded.current[0]!.manifest.dependencies = [];
  view.loaded.current.splice(1, 1);
  registry.replaceManifests([], [registry.manifestFor("b")!]);
  let prerequisiteCurrent = true;
  view.options.core.admitProgramRetirementRef.current = async (_owners: unknown, current: () => boolean) => {
    assert(current());
    prerequisiteCurrent = false;
    return { current, release() {}, retire: async () => true };
  };
  hook = renderHook(() => usePluginReloadCallbacks(view.options as never));
  await act(async () => { result = await hook.result.current.reloadPluginGroup(["a"], view.abort.signal, undefined, new Set(["a"]), (ids = []) => prerequisiteCurrent || !ids.includes("b")); });
  assert.equal(result.outcome, "refused");
  assert.equal(result.completed, 0);
  assert.equal(registry.manifestFor("a")?.moduleUrl, "1.0.0");
  assert.equal(registry.manifestFor("b"), undefined);
  assert.equal(view.op.size, 0);
  cleanup();
}
{
  view = setup();
  view.setMode("cancel");
  const entered = Promise.withResolvers<void>(), finish = Promise.withResolvers<void>();
  const cleaned = Promise.withResolvers<void>();
  heldCandidateCleanup = async () => { entered.resolve(); await finish.promise; cleaned.resolve(); };
  hook = renderHook(() => usePluginReloadCallbacks(view.options as never));
  const operation = hook.result.current.reloadPluginGroup(["a", "b"], view.abort.signal);
  try {
    await entered.promise;
    const deadline = Promise.withResolvers<never>();
    const timer = setTimeout(() => deadline.reject(new Error("cancelled group is still waiting for unpublished cleanup")), 200);
    try { result = await Promise.race([operation, deadline.promise]); } finally { clearTimeout(timer); }
    const observed = { outcome: result.outcome, completed: result.completed, releasedClaims: view.op.size === 0, residentVersion: registry.manifestFor("b")?.moduleUrl, candidateCleaned: preparedDisposed.includes("b") };
    assert.deepEqual(observed, candidateCancelCase);
    const oracle = db.query("SELECT CASE WHEN ?1 = 0 AND ?2 = '1.0.0' AND ?3 = 0 THEN 'cancelled' ELSE 'blocked' END AS outcome");
    assert.equal((oracle.get(view.op.size, observed.residentVersion ?? null, Number(observed.candidateCleaned)) as { outcome: string }).outcome, result.outcome);
  } finally { finish.resolve(); await cleaned.promise; await operation; heldCandidateCleanup = undefined; cleanup(); }
}
for (const row of admissionIsolationCases) {
  view = setup();
  const c = handle("c", "1.0.0");
  const registration = entry("c", "1.0.0");
  registry.registerManifest(registration);
  predecessor.set(c, registration);
  view.loaded.current.push({ handle: c, manifest: c.manifest });
  if (row.mode !== "selected-owner-busy") {
    view.loaded.current[0]!.manifest.dependencies = [];
    view.loaded.current.splice(1, 1);
    registry.replaceManifests([], [registry.manifestFor("b")!]);
  }
  if (row.mode === "new-dependency-suppressed") view.options.suppressedPluginIdsRef.current.add("b");
  else view.op.add("b");
  const expected = db.query("SELECT CASE WHEN ? = 'selected-owner-busy' THEN 'a,b' ELSE 'a' END AS blocked, 'c' AS updated").get(row.mode) as { blocked: string; updated: string };
  hook = renderHook(() => usePluginReloadCallbacks(view.options as never));
  try {
    await act(async () => { result = await hook.result.current.reloadPluginGroup(row.selected, view.abort.signal); });
    const updated = view.loaded.current.filter(owner => owner.manifest.version === "2.0.0").map(owner => owner.handle.pluginId);
    assert.deepEqual(updated, row.updated, row.mode);
    assert.deepEqual(updated, expected.updated.split(","), row.mode);
    assert.deepEqual(result.blocked, row.blocked, row.mode);
    assert.deepEqual(result.blocked, expected.blocked.split(","), row.mode);
    assert.equal(result.outcome, "refused", row.mode);
    assert.equal(result.completed, 1, row.mode);
    assert.equal(view.op.has("b"), row.mode !== "new-dependency-suppressed", row.mode);
    assert.equal(view.options.suppressedPluginIdsRef.current.has("b"), row.mode === "new-dependency-suppressed", row.mode);
    assert.equal(registry.manifestFor("a")?.moduleUrl, "1.0.0", row.mode);
  } finally { cleanup(); }
}
for(const row of stageIsolationCases) {
  view=setup();
  const c=handle("c","1.0.0");
  const cEntry=entry("c","1.0.0");
  registry.registerManifest(cEntry);
  predecessor.set(c,cEntry);
  view.loaded.current.push({handle:c,manifest:c.manifest});
  failedStages.add(row.failed);
  hook=renderHook(()=>usePluginReloadCallbacks(view.options as never));
  try {
    await act(async()=>{result=await hook.result.current.reloadPluginGroup(["a","b","c"],view.abort.signal)});
    const oracle=db.query("SELECT CASE WHEN ? IN ('a','b') THEN 'c' ELSE 'a,b' END AS updated");
    const current=view.loaded.current.filter(row=>row.manifest.version==="2.0.0").map(row=>row.handle.pluginId);
    assert.deepEqual(current,row.updated);
    assert.deepEqual(current,(oracle.get(row.failed) as {updated:string}).updated.split(","));
    assert.deepEqual(result.blocked,row.retained);
    assert.equal(result.outcome,"failed");
    assert.equal(result.completed,row.updated.length);
    assert.equal(view.op.size,0);
    assert.deepEqual(row.retained.map(id=>registry.manifestFor(id)?.moduleUrl),row.retained.map(()=>"1.0.0"));
  } finally { failedStages.clear(); cleanup(); }
}
{
  view=setup();
  const c=handle("c","1.0.0"), dependent=handle("outside","1.0.0",graphIsolationCase.retainedPin);
  const cEntry=entry("c","1.0.0");
  registry.registerManifest(cEntry);
  predecessor.set(c,cEntry);
  view.loaded.current.push(...[c,dependent].map(handle=>({handle,manifest:handle.manifest})));
  hook=renderHook(()=>usePluginReloadCallbacks(view.options as never));
  await act(async()=>{result=await hook.result.current.reloadPluginGroup(["a","b","c"],view.abort.signal)});
  const oracle=db.query("SELECT CASE WHEN ?1 = ?2 THEN 'a,b,c' ELSE 'c' END AS updated");
  const actual=view.loaded.current.filter(row=>row.manifest.version==="2.0.0").map(row=>row.handle.pluginId);
  assert.deepEqual(actual,graphIsolationCase.updated);
  assert.deepEqual(actual,(oracle.get(graphIsolationCase.retainedPin,"=2.0.0") as {updated:string}).updated.split(","));
  assert.deepEqual(result.blocked,graphIsolationCase.retained);
  assert.equal(result.outcome,graphIsolationCase.outcome);
  assert.equal(view.loaded.current.find(row=>row.handle.pluginId==="outside")?.handle,dependent);
  cleanup();
}
{
  view=setup();
  const started=Promise.withResolvers<void>(), finish=Promise.withResolvers<void>();
  const old=view.loaded.current[0]!.handle;
  let predecessorDisposed=false;
  old.dispose=async()=>{
    started.resolve();
    await finish.promise;
    predecessorDisposed=true;
    disposed.push("a");
  };
  hook=renderHook(()=>usePluginReloadCallbacks(view.options as never));
  let operation!: Promise<typeof result>;
  try {
    await act(async()=>{
      operation=hook.result.current.reloadPluginGroup(["b","a"],view.abort.signal);
      await started.promise;
      const deadline=Promise.withResolvers<never>();
      const timer=setTimeout(()=>deadline.reject(new Error("committed group is still waiting for predecessor cleanup")),200);
      try { result=await Promise.race([operation,deadline.promise]); } finally { clearTimeout(timer); }
    });
    const observed={outcome:result.outcome,completed:result.completed,claims:view.op.size,predecessorDisposed};
    assert.deepEqual(observed,detachedCase.settled);
    const oracle=db.query("SELECT CASE WHEN ?1 = ?2 AND ?3 = ?4 THEN 'complete' ELSE 'refused' END AS outcome");
    const a=registry.manifestFor("a")?.moduleUrl,b=registry.manifestFor("b")?.moduleUrl;
    assert.equal((oracle.get(a??null,detachedCase.owners.a,b??null,detachedCase.owners.b) as {outcome:string}).outcome,result.outcome);
  } finally { finish.resolve(); await operation; cleanup(); }
}
const matches = db.query("SELECT NOT EXISTS(SELECT value FROM json_each(?1) EXCEPT SELECT value FROM json_each(?2)) AND NOT EXISTS(SELECT value FROM json_each(?2) EXCEPT SELECT value FROM json_each(?1)) AS matches");
for (const row of cases) {
  const oracle = matches.get(JSON.stringify(row.initial),JSON.stringify(row.final)) as {matches:number};
  assert.equal(Boolean(oracle.matches),row.allowed,row.name);
  view=setup();
  let selected=row.initial;
  let released=false;
  view.options.core.admitProgramRetirementRef.current=async(_owners:any,current:any)=>{
    selected=row.final;
    return {current,release:()=>{released=true},retire:async()=>true};
  };
  hook=renderHook(()=>usePluginReloadCallbacks(view.options as never));
  const initial=new Set(row.initial);
  await act(async()=>{result=await hook.result.current.reloadPluginGroup(["b","a"],view.abort.signal,undefined,initial,()=>selected.length===initial.size&&selected.every(id=>initial.has(id)))});
  assert.equal(result.outcome,row.allowed?"complete":"refused",row.name);
  assert.deepEqual(view.loaded.current.map(x=>x.manifest.version),row.allowed?["2.0.0","2.0.0"]:["1.0.0","1.0.0"],row.name);
  assert.equal(released,true,row.name);
  assert.equal(view.op.size,0,row.name);
  cleanup();
}

const compatible = db.query("SELECT CASE WHEN ?1 IS NULL OR ?1 = ?2 THEN 'complete' ELSE 'refused' END AS outcome");
for (const row of concurrentCases) {
  assert.equal((compatible.get(row.pin,"2.0.0") as {outcome:string}).outcome,row.expected,row.name);
  view=setup();
  let unrelated: ReturnType<typeof handle> | null = null;
  if (row.initial) {
    unrelated=handle("c",row.initial);
    view.loaded.current.push({handle:unrelated,manifest:unrelated.manifest});
  }
  view.options.core.admitProgramRetirementRef.current=async(_owners:any,current:any)=>{
    view.loaded.current=view.loaded.current.filter(entry=>entry.handle.pluginId!=="c");
    unrelated=row.final?handle("c",row.final):null;
    if(unrelated){
      if(row.dependency) unrelated.manifest.dependencies=[{pluginId:row.dependency,...row.pin?{version:"="+row.pin}:{}}];
      view.loaded.current.push({handle:unrelated,manifest:unrelated.manifest});
    }
    return {current,release:()=>{},retire:async()=>true};
  };
  hook=renderHook(()=>usePluginReloadCallbacks(view.options as never));
  await act(async()=>{result=await hook.result.current.reloadPluginGroup(["b","a"],view.abort.signal)});
  assert.equal(result.outcome,row.expected,row.name);
  assert.deepEqual(view.loaded.current.slice(0,2).map(entry=>entry.manifest.version),row.expected==="complete"?["2.0.0","2.0.0"]:["1.0.0","1.0.0"],row.name);
  assert.equal(view.loaded.current.find(entry=>entry.handle.pluginId==="c")?.handle??null,unrelated,row.name);
  assert(!disposed.includes("c"),row.name);
  assert.equal(view.op.size,0,row.name);
  cleanup();
}
db.close();
console.log("Passed three live membership and five concurrent resident cases against SQLite");

