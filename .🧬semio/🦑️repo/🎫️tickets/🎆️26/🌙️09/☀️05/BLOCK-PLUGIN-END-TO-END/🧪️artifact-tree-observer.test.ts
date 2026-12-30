import { expect,test } from "bun:test";
import { JSDOM } from "jsdom";
import { createElement, useRef, act } from "react";
import { createRoot } from "react-dom/client";
import { useTreeWindowObserver, type TreeWindowContextValue } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🪟️tree-windows/🟦️.ts";
const dom=new JSDOM("<!doctype html><html><body><div id=mount></div></body></html>",{pretendToBeVisual:true});
Object.assign(globalThis,{window:dom.window,document:dom.window.document,HTMLElement:dom.window.HTMLElement,IS_REACT_ACT_ENVIRONMENT:true});
const key="block3d-play-document.representations";
const reports:any[]=[];const memories:any[]=[];
const channel:TreeWindowContextValue={bodyKey:"panel:framework.panel.artifact",openStates:{},setOpen:()=>{},reportWindows:(requests,viewportRows)=>reports.push({requests,viewportRows})};
function Probe({total,revision,store}:{total:number;revision:number;store:object}){
 const ref=useRef<HTMLDivElement>(null);useTreeWindowObserver(ref,channel,revision,store,memory=>memories.push(structuredClone([...memory])));
 return createElement("div",{"data-slot":"scroll-area","data-table-row-px":"24",ref},createElement("section",{"data-tree-window-key":key,"data-tree-window-path":key,"data-tree-window-total":total,"data-tree-window-offset":0,"data-tree-window-length":1},createElement("div",{"data-tree-window-row":0},"surface:r0")));
}
const rect=(top:number,height:number)=>({x:0,y:top,top,bottom:top+height,left:0,right:360,width:360,height,toJSON:()=>({})});
const proto=dom.window.HTMLElement.prototype;
Object.defineProperties(proto,{clientHeight:{configurable:true,get(){return this.getAttribute("data-slot")==="scroll-area"?360:0}},scrollHeight:{configurable:true,get(){return this.getAttribute("data-slot")==="scroll-area"?360:0}}});
proto.getBoundingClientRect=function(){return (this.getAttribute("data-slot")==="scroll-area"?rect(0,360):this.hasAttribute("data-tree-window-key")?rect(70,56):this.hasAttribute("data-tree-window-row")?rect(94,24):rect(0,0)) as DOMRect};
const frame=()=>new Promise(resolve=>setTimeout(resolve,35));
test("mounted observer reports appended window on a new store and revision",async()=>{
 const root=createRoot(document.getElementById("mount")!);const first={},second={};
 try{
  await act(async()=>{root.render(createElement(Probe,{total:1,revision:1,store:first}));await frame()});await act(frame);
  expect(reports.length).toBeGreaterThan(0);const initial=reports.at(-1)!;expect(initial.requests).toEqual([{nodeKey:key,offset:0,rows:9}]);expect(initial.viewportRows).toBe(15);
  expect(memories.at(-1)[0][1]).toMatchObject({total:1,capacity:null,asked:{key,offset:0,rows:1}});
  const settled=reports.length;await act(async()=>{document.querySelector('[data-slot="scroll-area"]')!.dispatchEvent(new dom.window.Event("scroll"));await frame()});expect(reports.length).toBe(settled);
  await act(async()=>{root.render(createElement(Probe,{total:2,revision:2,store:second}));await frame()});await act(frame);
  expect(reports.length).toBeGreaterThan(1);const grown=reports.at(-1)!;expect(grown.requests[0]).toMatchObject({nodeKey:key,offset:0});expect(grown.requests[0].rows).toBeGreaterThanOrEqual(2);
  expect(grown.requests).not.toEqual(initial.requests);expect(memories.at(-1)[0][1]).toMatchObject({total:2,capacity:null,asked:{key,offset:0,rows:2}});
  await act(async()=>{root.render(createElement(Probe,{total:2,revision:3,store:second}));await frame()});await act(frame);
  expect(memories.at(-1)[0][1]).toMatchObject({total:2,capacity:1});
  await act(async()=>{root.render(createElement(Probe,{total:1,revision:4,store:second}));await frame()});await act(frame);
  expect(memories.at(-1)[0][1]).toMatchObject({total:1,capacity:null});const before=reports.length;
  await act(async()=>{root.render(createElement(Probe,{total:2,revision:4,store:{}}));await frame()});await act(frame);
  expect(reports.length).toBeGreaterThan(before);expect(reports.at(-1).requests[0].rows).toBeGreaterThanOrEqual(2);
  expect(memories.at(-1)[0][1]).toMatchObject({total:2,capacity:null,asked:{key,offset:0,rows:2}});

 }finally{await act(async()=>root.unmount());dom.window.close()}
});
