import assert from "node:assert/strict";
import {fileURLToPath} from "node:url";
import {mock} from "bun:test";
import {JSDOM} from "jsdom";
import {Database} from "bun:sqlite";
import {readFile} from "node:fs/promises";
import Ajv from "ajv";
import fixture from "./react-store-group.cases.json";
import {createExtensionSource} from "../../../../../../../🧰️framework/🔨️modules/🎠️kernel/🔌️plugin-source/🟦️.ts";
const schema={type:"object",required:["cases"],additionalProperties:false,properties:{cases:{type:"array",items:{type:"object",required:["id","source","resident","retained"],additionalProperties:false,properties:{id:{type:"string"},source:{type:"string"},resident:{type:"string"},retained:{type:"boolean"}}}}}};assert(new Ajv().validate(schema,fixture));
const db=new Database(":memory:"),oracle=db.query("WITH value AS (SELECT substr(?2,length(?1)+1) AS suffix, CASE WHEN instr(?1,'?')>0 THEN '&v=' ELSE '?v=' END AS prefix) SELECT (?1=?2 OR (substr(?2,1,length(?1))=?1 AND substr(suffix,1,length(prefix))=prefix AND length(substr(suffix,length(prefix)+1))>0 AND substr(suffix,length(prefix)+1) NOT GLOB '*[^0-9]*')) AS retained FROM value");
const dom=new JSDOM("<!doctype html><html><body></body></html>",{url:"http://localhost"});Object.assign(globalThis,{window:dom.window,document:dom.window.document,navigator:dom.window.navigator,HTMLElement:dom.window.HTMLElement,IS_REACT_ACT_ENVIRONMENT:true});
const base="../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/";
const path=(name:string)=>fileURLToPath(new URL(base+name,import.meta.url));
const {PluginOperationSetV1}=await import(new URL(base+"../🧵️backbone-worker/🔧️plugin-install-state/🔀️operations/🟦️.ts",import.meta.url).href);
const listeners:Array<(event:unknown)=>void>=[];
const source=createExtensionSource({extensions:[],extensionModuleUrl:()=>""} as never,listener=>{listeners.push(listener);return()=>{const index=listeners.indexOf(listener);if(index>=0)listeners.splice(index,1)}});
const loaded={current:[] as any[]},urls={current:new Map<string,string>()},operations=new PluginOperationSetV1(),calls:string[]=[];let suppression:Set<string>;
const state={catalog:{plugins:[],extensions:[],moduleUrl:(id:string)=>`/${id}`},pluginSource:source,pluginOpInFlightRef:{current:operations},loadedPluginsRef:loaded,pluginInstallAbortsRef:{current:new Map()},pluginModuleUrlByIdRef:urls,sessionRef:{current:null},directoryHomeOwnerRef:{current:null},contributorInstancesRef:{current:new Map()}};
mock.module(path("🧱️lifecycle-state-and-install/🟦️.ts"),()=>({usePluginLifecycleState:()=>state,usePluginInstallCallbacks:(options:any)=>{suppression=options.suppressedPluginIdsRef.current;return {installPlugin:async(id:string,_stamp:unknown,_signal:unknown,intent:any)=>{calls.push(id);if(intent.selectedPluginIds.has(id))suppression.delete(id);loaded.current.push({handle:{pluginId:id},manifest:{pluginId:id,tags:["semio-artifacts"],dependencies:[]}});return "loaded"}}}}));
mock.module(path("🔄️reload-and-extension-callbacks/🟦️.ts"),()=>({useExtensionCallbacks:()=>({}),usePluginReloadCallbacks:()=>({reloadPlugin:async()=>"loaded",reloadPluginGroup:async()=>({outcome:"complete",completed:0,total:0,blocked:[]}),uninstallPlugin:async(id:string)=>{loaded.current=loaded.current.filter(row=>row.handle.pluginId!==id)}})}));
mock.module(path("⏳️on-demand-activation/🟦️.ts"),()=>({useOnDemandActivation:()=>({})}));
const {usePluginLifecycle}=await import(path("🟦️.ts"));const {renderHook,act,cleanup}=await import("@testing-library/react");let sequence=0,epochCounter=0;
const engine=new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/",import.meta.url),effectText=await readFile(new URL("🧱️elements/🏛️ShellHost/🎮️focus-and-input/⌨️registers-and-context-menu/🟦️.tsx",engine),"utf8");
const start=effectText.lastIndexOf("  useEffect(() => {",effectText.indexOf("const registryIds = new Set")),end=effectText.indexOf("\n\n  useEffect(() => { sourceWorkWakeRef.current()",start);assert(start>=0&&end>start);
const transpile=(text:string)=>new Bun.Transpiler({loader:"ts"}).transformSync(text),names=["useEffect","registry","extensionRegistry","pluginInstallConcurrency","suppressedPluginIdsRef","loadedPluginsRef","pluginArtifactRebuiltAtRef","pluginModuleUrlByIdRef","pluginAvailabilityRouteV1","reloadPlugin","installPlugin","uninstallPlugin","pluginSource","pluginSourceActionsV1","pluginOpInFlightRef","sameGroupSourceUrlV1","sessionRef","sourceWorkWakeRef","sourcePrimaryPluginIdRef","captureProgramRetirementOwnersV1","hasRequiredPluginDependent","localPluginDependencyNodes","pluginHandleHasActiveWorkV1","onPluginHandleWorkIdleV1","sourceInputsRef"];
const activateEffect=new Function(...names,transpile(effectText.slice(start,end)));
const activate=(...args:any[])=>activateEffect(...args,{current:null},{current:()=>{}},{current:"host"},()=>[],()=>false,()=>[],()=>false,()=>()=>{},{current:{registry:args[1],extensionRegistry:args[2],pluginOpInFlightRef:args[14],suppressedPluginIdsRef:args[4],loadedPluginsRef:args[5],sessionRef:{current:null},pluginModuleUrlByIdRef:args[7],pluginArtifactRebuiltAtRef:args[6],installPlugin:args[10],reloadPlugin:args[9],uninstallPlugin:args[11]}});
const {sameGroupSourceUrlV1}=await import(new URL("🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/group-entries.ts",engine).href);
const {pluginSourceActionsV1}=await import(new URL("🧱️elements/🛠️ShellHelpers/🧩️extension-lifecycle/🟦️.ts",engine).href),routeText=await readFile(new URL("🧱️elements/🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx",engine),"utf8"),routeStart=routeText.indexOf("export function pluginAvailabilityRouteV1"),routeEnd=routeText.indexOf("\n}",routeStart)+2;
const route=new Function(transpile(routeText.slice(routeStart,routeEnd).replace("export ",""))+"\nreturn pluginAvailabilityRouteV1;")();
const publishSnapshot = (epoch: string, extensions: readonly object[]) => {
  const revision = ++sequence;
  for (const receive of [...listeners]) receive({kind:"snapshot",epoch,revision,extensions});
};
for(const row of fixture.cases){assert.equal(Boolean((oracle.get(row.source,row.resident)as{retained:number}).retained),row.retained,row.id);listeners.length=0;loaded.current=[{handle:{pluginId:"fixture"},manifest:{pluginId:"fixture",tags:["semio-artifacts"],dependencies:[]}}];urls.current.set("fixture",row.resident);calls.length=0;let epoch=(++epochCounter).toString(16).padStart(32,"0");
 const extension = {extensionId:"fixture",installedAt:100,moduleUrl:row.source,tags:[row.retained ? "semio-artifacts" : "video"],dependencies:[]};
 const hook=renderHook(()=>usePluginLifecycle({openDocumentSessionsRef:{current:new Map()}} as never));await act(async()=>{publishSnapshot(epoch,[extension])});
 await act(async()=>{await hook.result.current.changePluginGroup("semio-artifacts","unload")});
 assert.equal(hook.result.current.suppressedPluginIdsRef.current.has("fixture"),true,row.id);
 assert.equal(hook.result.current.retainedGroupEntries.some(entry=>entry.pluginId==="fixture"),row.retained,row.id);
 if(row.retained){let close!:()=>void;const automatic:string[]=[];const mount=()=>activate((effect:()=>()=>void)=>{close=effect()},[],[],()=>1,hook.result.current.suppressedPluginIdsRef,loaded,{current:new Map()},urls,route,async(id:string)=>{automatic.push(id)},async(id:string)=>{automatic.push(id)},async()=>{},source,pluginSourceActionsV1,{current:operations},sameGroupSourceUrlV1);mount();
   await act(async()=>{publishSnapshot(epoch,[extension]);await Promise.resolve()});assert.deepEqual(automatic,[],row.id);close();mount();epoch=(++epochCounter).toString(16).padStart(32,"0");
   await act(async()=>{publishSnapshot(epoch,[extension]);await Promise.resolve()});assert.deepEqual(automatic,[],row.id);assert.equal(hook.result.current.suppressedPluginIdsRef.current.has("fixture"),true,row.id);close();
   await act(async()=>{await hook.result.current.changePluginGroup("semio-artifacts","load")});assert.deepEqual(calls,["fixture"],row.id);assert.equal(hook.result.current.suppressedPluginIdsRef.current.has("fixture"),false,row.id)}
 cleanup();
}
{
  calls.length = 0;
  loaded.current = [{ handle: {pluginId:"base"}, manifest:{pluginId:"base",version:"1.0.0",tags:[],dependencies:[]} }];
  const hook = renderHook(() => usePluginLifecycle({openDocumentSessionsRef:{current:new Map()}} as never));
  const epoch = (++epochCounter).toString(16).padStart(32,"0");
  const candidate = {extensionId:"cold-extension",installedAt:100,moduleUrl:"/store/cold/hash/bridge.js",tags:["3d-artifacts"],dependencies:[{pluginId:"base",version:"=1.0.0"}]};
  await act(async () => { publishSnapshot(epoch,[candidate]); });
  assert.deepEqual(hook.result.current.discoveredGroupEntries.find(entry=>entry.pluginId===candidate.extensionId), {
    pluginId:candidate.extensionId,moduleUrl:candidate.moduleUrl,tags:candidate.tags,dependencies:candidate.dependencies,
  });
  assert.deepEqual(calls, [], "discovery must keep a disk-installed plugin unloaded");
  await act(async () => { await hook.result.current.changePluginGroup("3d-artifacts","load"); });
  assert.deepEqual(calls, [candidate.extensionId]);
  cleanup();
}
db.close();console.log("Passed actual React group hook and extension source: unloaded tags, exact source identity, snapshots and explicit reload");
