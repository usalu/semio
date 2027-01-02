import { expect,test } from "bun:test";
import { JSDOM } from "jsdom";
import { createElement } from "react";

test("mounted Sync panel cancels retired scope and locale and ignores late evidence",async()=>{
 const dom=new JSDOM("<!doctype html><html><body></body></html>",{url:"http://localhost/"});
 const names=["window","document","navigator","HTMLElement","Element","Node","MutationObserver","getComputedStyle","IS_REACT_ACT_ENVIRONMENT"] as const;
 const original=new Map(names.map(name=>[name,Object.getOwnPropertyDescriptor(globalThis,name)]));
 const values={window:dom.window,document:dom.window.document,navigator:dom.window.navigator,HTMLElement:dom.window.HTMLElement,Element:dom.window.Element,Node:dom.window.Node,MutationObserver:dom.window.MutationObserver,getComputedStyle:dom.window.getComputedStyle.bind(dom.window),IS_REACT_ACT_ENVIRONMENT:true};
 for(const name of names)Object.defineProperty(globalThis,name,{value:values[name],configurable:true,writable:true});
 let cleanup:(()=>void)|undefined;
 try{
  const {render,fireEvent,act,cleanup:dispose}=await import("@testing-library/react/pure");cleanup=dispose;
  const {SharedCheckpointPanelV1}=await import("./panel.tsx");
  type Evidence={spaceId:string;documentId:string;checkpointId:string;descriptorDigestV1:string;head:number;aggregateSha256:string};
  const calls:{scope:{spaceId:string;documentId:string};signal:AbortSignal;resolve:(value:Evidence)=>void}[]=[];
  const observe=(scope:{spaceId:string;documentId:string},signal:AbortSignal)=>new Promise<Evidence>(resolve=>calls.push({scope,signal,resolve}));
  const authority={userId:"u"},retainedA={},retainedB={};
  const entryA={scope:{spaceId:"s",documentId:"a"},hubActor:{}},entryB={scope:{spaceId:"s",documentId:"b"},hubActor:{}};
  const retired=new WeakSet<object>();
  const core={openDocumentSessionsRef:{current:new Map([["a",entryA],["b",entryB]])},browserActorUiByRuntimeKeyRef:{current:new Map([["a",retainedA],["b",retainedB]])},retiredSessionDocumentOwnersRef:{current:retired},verifiedSessionAuthority:authority,identity:{userId:"u"},observeMountedCheckpointV1:observe};
  const element=(runtimeKey:string,locale:"en"|"de",owner=core)=>createElement(SharedCheckpointPanelV1,{core:owner as never,runtimeKey,locale});
  const evidence=(documentId:string,head:number)=>({spaceId:"s",documentId,checkpointId:"a".repeat(64),descriptorDigestV1:"b".repeat(64),head,aggregateSha256:"c".repeat(64)});
  const ui=render(element("a","en"));
  fireEvent.click(ui.getByRole("button",{name:"Verify shared checkpoint"}));
  expect(calls).toHaveLength(1);expect(ui.getByRole("status").textContent).toBe("Verifying");
  ui.rerender(element("b","en"));expect(calls[0]!.signal.aborted).toBe(true);
  await act(async()=>{calls[0]!.resolve(evidence("a",1));});
  expect(ui.queryByText("1")).toBeNull();
  fireEvent.click(ui.getByRole("button",{name:"Verify shared checkpoint"}));
  expect(calls[1]!.scope.documentId).toBe("b");
  ui.rerender(element("b","de"));expect(calls[1]!.signal.aborted).toBe(true);
  await act(async()=>{calls[1]!.resolve(evidence("b",2));});
  expect(ui.queryByText("2")).toBeNull();
  fireEvent.click(ui.getByRole("button",{name:"Gemeinsamen Prüfpunkt prüfen"}));
  expect(ui.getByRole("status").textContent).toBe("Prüfung läuft");
  await act(async()=>{calls[2]!.resolve(evidence("b",3));});
  expect(ui.getByRole("status").textContent).toBe("Zuletzt geprüft");
  expect(ui.getByText("3")).toBeTruthy();expect(ui.getByText("b")).toBeTruthy();
  fireEvent.click(ui.getByRole("button",{name:"Gemeinsamen Prüfpunkt prüfen"}));
  ui.rerender(element("b","de",{...core,identity:{userId:"foreign"}}));
  expect(calls[3]!.signal.aborted).toBe(true);
  await act(async()=>{calls[3]!.resolve(evidence("b",4));});
  expect(ui.container.textContent).toBe("");
  ui.rerender(element("b","de"));
  fireEvent.click(ui.getByRole("button",{name:"Gemeinsamen Prüfpunkt prüfen"}));
  core.browserActorUiByRuntimeKeyRef.current.set("b",{});
  ui.rerender(element("b","de"));expect(calls[4]!.signal.aborted).toBe(true);
  await act(async()=>{calls[4]!.resolve(evidence("b",5));});expect(ui.queryByText("5")).toBeNull();
  fireEvent.click(ui.getByRole("button",{name:"Gemeinsamen Prüfpunkt prüfen"}));
  retired.add(entryB);ui.rerender(element("b","de"));expect(calls[5]!.signal.aborted).toBe(true);
  await act(async()=>{calls[5]!.resolve(evidence("b",6));});expect(ui.container.textContent).toBe("");
 }finally{
  cleanup?.();dom.window.close();
  for(const name of names){const descriptor=original.get(name);if(descriptor)Object.defineProperty(globalThis,name,descriptor);else Reflect.deleteProperty(globalThis,name);}
 }
});
