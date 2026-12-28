import { test, expect } from "bun:test";
import { JSDOM } from "jsdom";
import { useOperationCompletionSubscriptions } from "../🟦️.ts";
import { quietOperationFaultsV1, operationFaultSettlers, settleOperationFault, typedOperationFaultError } from "../../../../🔌️PluginRuntime/📬️typed-result/🟦️.ts";
import fixture from "./🔣️quiet.json";

const dom = new JSDOM("<!doctype html><body></body>", { url: "http://localhost" });
Object.assign(globalThis, { window: dom.window, document: dom.window.document, navigator: dom.window.navigator, Element: dom.window.Element, Node: dom.window.Node, MutationObserver: dom.window.MutationObserver, IS_REACT_ACT_ENVIRONMENT: true });
const { renderHook, waitFor, cleanup, act } = await import("@testing-library/react/pure");

test("quiet completion faults keep their exact receiver and operation across all instance roles", async () => {
 const completions=new Map<number,(completion: any)=>void>(), notices:string[]=[];
 const app=(id:string)=>({id,modes:[],defaultModeId:"main"});
 const plugin={pluginId:"test",subscribeOperationCompletions:(id:number,callback:(value:any)=>void)=>{completions.set(id,callback);return()=>completions.delete(id)},
   subscribeOperationDiagnostics:()=>()=>{},subscribeOperationFaults:()=>()=>{}};
 const ids=fixture.cases.map(row=>row.instanceId), [primary,spawned,contributor]=ids;
 const session={pluginId:"test",instanceId:primary!,app:app("primary"),viewState:{}};
 const owner=()=>({inputSeq:null});
 const core={session,loadedPluginsRef:{current:[{handle:plugin,manifest:{apps:[app("primary"),app("spawned"),app("contributor")]}}]},
  settleOperation:()=>{},applyHistoryPatch:()=>{},captureProgramEffectOwner:owner,applyLeftoverInteractionView:()=>{},dropForRetiredInstance:()=>{},isCurrentEffectOwner:()=>true,
  hostMode:true,spawnedAppsRef:{current:[{pluginId:"test",instanceId:spawned!,appId:"spawned"}]},spawnedRosterKey:"spawned",
  spawnedWorkspacesRef:{current:{read:()=>({activeModeId:"main"})}},showTransientNoticeRef:{current:(text:string)=>notices.push(text)},uiTerminologyRef:{current:"native"},
  contributorInstancesRef:{current:new Map([["contributor",{pluginId:"test",appId:"contributor",instance:Promise.resolve(contributor!),viewState:{}}]])},contributorRosterKey:"contributor",
  applyHostEffects:async()=>{}};
 const previousLanguage=document.documentElement.lang;
 document.documentElement.lang="en";
 renderHook(()=>useOperationCompletionSubscriptions(core as unknown as Parameters<typeof useOperationCompletionSubscriptions>[0]));
 await waitFor(()=>expect(completions.size).toBe(3));
 for (const row of fixture.cases) {
  quietOperationFaultsV1(row.instanceId,BigInt(fixture.quietOperation));
  const emit=(operation:string)=>completions.get(row.instanceId)!({instanceId:row.instanceId,operation:BigInt(operation),fault:{fault:{code:fixture.faultCode}},requestedEffects:[],uiScope:{kind:"none"}});
  const before=notices.length;
  act(()=>emit(fixture.quietOperation));
  expect(notices.length).toBe(before);
  act(()=>emit(fixture.otherOperation));
  expect(notices.slice(before)).toEqual([fixture.expectedNotice]);
  const settledBefore=notices.length;
  operationFaultSettlers.set(row.instanceId,new Set([()=>emit(fixture.settlingOperation)]));
  try { act(()=>{expect(settleOperationFault(row.instanceId,BigInt(fixture.settlingOperation),typedOperationFaultError("{}"))).toBe(true)}); } finally {operationFaultSettlers.delete(row.instanceId)}
  expect(notices.slice(settledBefore)).toEqual(row.settlingNotice ? [fixture.expectedNotice] : []);
 }
 cleanup();
 document.documentElement.lang=previousLanguage;
});
