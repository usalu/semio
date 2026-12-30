import { test, expect } from "bun:test";
import { JSDOM } from "jsdom";
import { useOperationProgressSubscriptions } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📡️operation-subscriptions/🟦️.ts";
import { publicationRegistry } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⏳️document-publication/🟦️.ts";
const dom = new JSDOM("<!doctype html><body></body>",{url:"http://localhost"});
Object.assign(globalThis,{window:dom.window,document:dom.window.document,navigator:dom.window.navigator,Element:dom.window.Element,Node:dom.window.Node,MutationObserver:dom.window.MutationObserver,IS_REACT_ACT_ENVIRONMENT:true});
const {renderHook,cleanup} = await import("@testing-library/react/pure");

test("the actual unsolicited subscriber admits once and waits for refresh before receipt",async()=>{
 let receive!: (effects:any[])=>boolean, resume!:()=>void, pending=0;
 const paused=new Promise<void>(resolve=>{resume=resolve;}); const events:string[]=[];
 const plugin={pluginId:"p",subscribeOperationProgress:()=>()=>{},subscribeUnsolicitedHostEffects:(_:number,fn:typeof receive)=>{receive=fn;return()=>{};}};
 const session={pluginId:"p",instanceId:4,app:{id:"a"},viewState:{}};
 const core={session,loadedPluginsRef:{current:[{handle:plugin}]},applyHistoryPatch:()=>{},captureProgramEffectOwner:()=>({plugin,session,inputSeq:null}),dropForRetiredInstance:()=>{},isCurrentEffectOwner:()=>true,hostMode:false,spawnedAppsRef:{current:[]},spawnedRosterKey:"",spawnedWorkspacesRef:{current:{}},contributorInstancesRef:{current:new Map()},contributorRosterKey:"",sessionWorkRef:{current:{begin:()=>{pending++;return()=>{pending--}}}},sealedInstancesRef:{current:{sealed:()=>false}},applyHostEffects:async (_:unknown,_s:unknown,_scope:unknown,_owner:unknown,_body:unknown,observe:(p:string)=>void)=>{events.push("load");await paused;events.push("refresh");observe("applied")}};
 renderHook(()=>useOperationProgressSubscriptions(core as never));
 const token={receiver:4,operation:9n,generation:2n,sequence:3,attempt:1};const entry=publicationRegistry.open(plugin,4)!;entry.join.bind(token);publicationRegistry.terminal(plugin,token,{kind:"one",sequence:3,attempt:1});
 expect(receive([{loadDocument:{pack:[1],spr:[2]},operationOrigin:token}])).toBe(true);expect(pending).toBe(1);let settled=false;const result=entry.join.wait().then(value=>{settled=true;return value});await Promise.resolve();expect(settled).toBe(false);resume();expect(await result).toBe(true);await new Promise(resolve=>setTimeout(resolve,0));expect(pending).toBe(0);expect(events).toEqual(["load","refresh"]);entry.close();cleanup();
});

import { createElement } from "react";
import { renderToString } from "react-dom/server";
import { useApplyHostEffects } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/🟦️.ts";
import { createDocumentSwitchesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔀️document-switch/🟦️.ts";

test("the subscriber waits through the real host load pass and publication", async () => {
 const events:string[]=[];let receive!:(effects:any[])=>boolean,resume!:()=>void,pending=0;const pause=new Promise<void>(resolve=>{resume=resolve});const controller=new AbortController();
 const plugin={pluginId:"p",loadAppDocumentArchive(){},subscribeOperationProgress:()=>()=>{},subscribeUnsolicitedHostEffects:(_:number,fn:typeof receive)=>{receive=fn;return()=>{}}};
 const session={pluginId:"p",instanceId:4,app:{id:"a",label:"A",windowKinds:[]},viewState:{}};const owner={plugin,session,inputSeq:null,browserActor:{refresh:()=>{events.push("refresh");return true}}};
 const core:any={session,documents:{documentSwitchesV1:createDocumentSwitchesV1()},loadedPlugins:[{handle:plugin}],loadedPluginsRef:{current:[{handle:plugin}]},uiTerminologyRef:{current:{}},uiLocaleRef:{current:"en"},historyStore:{update(){}},loadDocumentPair:async()=>{events.push("load");await pause;events.push("bind");return true},isCurrentEffectOwner:()=>true,refreshHistorySnapshot:async()=>{events.push("history")},captureEffectOwner:()=>owner,captureProgramEffectOwner:()=>owner,dropForSealedInstance:()=>false,dropForRetiredInstance:()=>false,sealedInstancesRef:{current:{sealed:()=>false}},openDocumentSessionsRef:{current:new Map()},contributorInstancesRef:{current:new Map()},contributorRosterKey:"",documentTransferRef:{current:{trackDocumentTransfer:()=>({signal:controller.signal,progress(){},finish(){}}),notifyDocumentTransfer(){}}},documentLoadGateRef:{current:{markCancelling(){},cancelling:()=>false}},operationDocumentLoads:{begin:()=>({signal:controller.signal,finish(){}})},focusedExampleProgramRef:{current:null},exampleBeforePickByProgramRef:{current:new Map()},committedExamplesByProgramRef:{current:new Map()},applyHostEffectsRef:{current:null},spawnedAppsRef:{current:[]},spawnedRosterKey:"",spawnedWorkspacesRef:{current:{}},sessionRef:{current:session},sessionWorkRef:{current:{begin:()=>{pending++;return()=>{pending--}}}},dispatch(){},hostMode:false};
 function Host(){useApplyHostEffects(core);return null}renderToString(createElement(Host));renderHook(()=>useOperationProgressSubscriptions(core));
 const token={receiver:4,operation:10n,generation:2n,sequence:3,attempt:1};const entry=publicationRegistry.open(plugin,4)!;entry.join.bind(token);publicationRegistry.terminal(plugin,token,{kind:"one",sequence:3,attempt:1});
 expect(receive([{loadDocument:{pack:[1],spr:[2]},operationOrigin:token}])).toBe(true);let settled=false;const result=entry.join.wait().then(value=>{settled=true;return value});await Promise.resolve();expect(settled).toBe(false);expect(pending).toBe(1);resume();expect(await result).toBe(true);await new Promise(resolve=>setTimeout(resolve,0));expect(events).toEqual(["load","bind","history","refresh"]);expect(pending).toBe(0);entry.close();cleanup();
});
