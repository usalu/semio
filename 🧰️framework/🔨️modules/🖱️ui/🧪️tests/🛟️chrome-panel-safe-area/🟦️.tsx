/** 🪟️ Mounted panes consume shell occupancy without reserving the canvas body. */
import * as React from "react";
import {act,render} from "@testing-library/react";
import {expect,it} from "vitest";
import { createMemoryStoragePort } from "../../🔨️modules/🗄️storage-port/🟦️.ts";
import { Window } from "@semio-tech/ui-react/source";
import { Pane, PaneHost } from "../../🧱️elements/📌️WindowPane/🟦️.tsx";
import { measureWindowChromeInsets, publishShellChromePanelBox } from "../../🔨️modules/🛟️chrome-safe-area/🟦️.tsx";
import { type Anchor } from "../../🔨️modules/⚓️panel-anchor/🟦️.ts";
import {ShellScopeProvider,createShellScope} from "../../🧱️elements/🐚️ShellScope/🟦️.tsx";
import { uiDataLabel } from "../../🧱️elements/🎗️UiLabel/🟦️.tsx";
import fixture from "../🧫️fixtures/🛟️chrome-panel-safe-area/🔣️.json";

const rect=(box:readonly number[],inline=0,block=0):DOMRect=>({x:box[0]!+inline,y:box[1]!+block,left:box[0]!+inline,top:box[1]!+block,right:box[0]!+inline+box[2]!,bottom:box[1]!+block+box[3]!,width:box[2]!,height:box[3]!,toJSON:()=>({})}) as DOMRect;

it("moves each mounted pane clear of its shell panel and restores its authored anchor on close",()=>{
 const original=Element.prototype.getBoundingClientRect;
 const rows=fixture.filter(row=>row.id.startsWith("folded-"));
 for(const row of rows){
  const root=document.createElement("div"),app=document.createElement("div");root.append(app);document.body.append(root);
  const scope=createShellScope({shellId:"pane-safe-"+row.id,storage:createMemoryStoragePort(),initialLocale:"en"});scope.rootRef.current=root;
  Element.prototype.getBoundingClientRect=function(){
   if(this.getAttribute("data-slot")==="pane-host")return rect(row.host);
   if(this.getAttribute("data-slot")==="test-safe-pane")return rect(row.affordance,Number(this.getAttribute("data-safe-area-inline")??0)*(row.anchor.includes("right")?-1:1),Number(this.getAttribute("data-safe-area-block")??0)*(row.anchor.includes("bottom")?-1:1));
   return original.call(this);
  };
  const view=render(<ShellScopeProvider scope={scope}><PaneHost><Pane id={row.id} anchor={row.anchor as Anchor} icon="layers" label={uiDataLabel(row.id)} overlaySlot="test-safe-pane" chromePanelGapPx={row.gap}>Body</Pane></PaneHost></ShellScopeProvider>,{container:app});
  try{
   const pane=app.querySelector('[data-slot="test-safe-pane"]')!;
   act(()=>{for(const [i,p] of row.panels.entries())publishShellChromePanelBox(root,String(i),row.anchor as Anchor,{left:p[0]!,top:p[1]!,right:p[0]!+p[2]!,bottom:p[1]!+p[3]!});});
   expect(Number(pane.getAttribute("data-safe-area-inline")??0),row.id).toBe(row.expected.inline);
   expect(Number(pane.getAttribute("data-safe-area-block")??0),row.id).toBe(row.expected.block);
   act(()=>{for(const [i] of row.panels.entries())publishShellChromePanelBox(root,String(i),row.anchor as Anchor,null);});
   expect(pane.getAttribute("data-safe-area-inline")).toBeNull();
   expect(pane.getAttribute("data-safe-area-block")).toBeNull();
  }finally{view.unmount();root.remove();Element.prototype.getBoundingClientRect=original;}
 }
 expect(rows).toHaveLength(8);
});

it("connects the Window Actions pane outside PaneHost to the live window bounds",()=>{
 const original=Element.prototype.getBoundingClientRect;
 const root=document.createElement("div"),app=document.createElement("div");root.append(app);document.body.append(root);
 const scope=createShellScope({shellId:"window-pane-safe",storage:createMemoryStoragePort(),initialLocale:"en"});scope.rootRef.current=root;
 Element.prototype.getBoundingClientRect=function(){
  if(this.getAttribute("data-slot")==="window-body")return rect([0,40,960,600]);
  if(this.getAttribute("data-slot")==="window-engagement-overlay")return rect([8,48,90,22],Number(this.getAttribute("data-safe-area-inline")??0),Number(this.getAttribute("data-safe-area-block")??0));
  return original.call(this);
 };
 const view=render(<ShellScopeProvider scope={scope}><Window id="safe-actions" active fill actionPane={<button>Undo</button>}><div data-testid="canvas">Canvas</div></Window></ShellScopeProvider>,{container:app});
 try{
  const pane=app.querySelector('[data-slot="window-engagement-overlay"]')!;
  act(()=>publishShellChromePanelBox(root,"artifact","top-left",{left:4,top:44,right:304,bottom:636}));
  expect(Number(pane.getAttribute("data-safe-area-inline")??0)).toBe(Math.ceil(304-0.5-8));
  expect(Number(pane.getAttribute("data-safe-area-block")??0)).toBe(0);
  expect(app.querySelector('[data-testid="canvas"]')?.closest('[data-slot="pane-host-root"]')).not.toBeNull();
 }finally{view.unmount();root.remove();Element.prototype.getBoundingClientRect=original;}
});

it("measures the pill rows of the nearest window body and ignores nested panes and other bodies",()=>{
 const host=document.createElement("div");
 host.innerHTML=`<div data-slot="window-body" id="body">
  <canvas id="canvas"></canvas>
  <div data-slot="window-engagement-overlay"><div data-window-frame><div data-window-frame-chip data-dock="top" id="actions"></div><div data-slot="window-engagement-body"><div data-window-frame><div data-window-frame-chip data-dock="top" id="nested"></div></div></div></div></div>
  <div data-slot="utility-bar-overlay"><div data-window-frame><div data-window-frame-chip data-dock="bottom" id="utilities"></div></div></div>
  <div data-slot="window-body" id="inner"><div data-slot="window-search-overlay"><div data-window-frame><div data-window-frame-chip data-dock="top" id="other"></div></div></div></div>
 </div>`;
 document.body.append(host);
 const place=(id:string,[left,top,width,height]:readonly number[])=>{host.querySelector<HTMLElement>("#"+id)!.getBoundingClientRect=()=>rect([left!,top!,width!,height!]);};
 place("canvas",[0,0,800,600]);place("actions",[0,0,120,28]);place("nested",[0,28,120,300]);place("utilities",[0,572,120,28]);place("other",[0,0,120,90]);
 expect(measureWindowChromeInsets(host.querySelector("#canvas"))).toEqual({top:28,right:0,bottom:28,left:0});
 expect(measureWindowChromeInsets(null)).toEqual({top:0,right:0,bottom:0,left:0});
 host.remove();
});
