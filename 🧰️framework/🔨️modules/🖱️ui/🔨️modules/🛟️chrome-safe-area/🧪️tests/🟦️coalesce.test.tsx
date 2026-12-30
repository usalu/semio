import * as React from "react";
import {act,cleanup,render} from "@testing-library/react";
import {afterEach,expect,it,vi} from "vitest";
import {useChromePanelSafeArea} from "../🟦️.tsx";
import fixture from "./🔣️coalesce.json";
afterEach(()=>{cleanup();vi.restoreAllMocks();vi.unstubAllGlobals();});
it("coalesces resize, priority mutations and window resize and cancels on unmount",()=>{
 let next=0,reads=0;const frames=new Map<number,FrameRequestCallback>(),resizes:{callback:ResizeObserverCallback;targets:Set<Element>}[]=[],mutations:{callback:MutationCallback;target?:Node}[]=[];
 class Resize {row:{callback:ResizeObserverCallback;targets:Set<Element>};constructor(callback:ResizeObserverCallback){this.row={callback,targets:new Set()};resizes.push(this.row);}observe(target:Element){this.row.targets.add(target);}unobserve(target:Element){this.row.targets.delete(target);}disconnect(){this.row.targets.clear();}}
 class Mutation {row:{callback:MutationCallback;target?:Node};constructor(callback:MutationCallback){this.row={callback};mutations.push(this.row);}observe(target:Node){this.row.target=target;}disconnect(){this.row.target=undefined;}takeRecords(){return [];}}
 vi.stubGlobal("ResizeObserver",Resize);vi.stubGlobal("MutationObserver",Mutation);vi.stubGlobal("requestAnimationFrame",(callback:FrameRequestCallback)=>{const id=++next;frames.set(id,time=>{frames.delete(id);callback(time);});return id;});vi.stubGlobal("cancelAnimationFrame",(id:number)=>frames.delete(id));
 const rect=(v:number[])=>new DOMRect(v[0],v[1],v[2],v[3]),priority=document.createElement("div");priority.getBoundingClientRect=()=>rect(fixture.priority);
 const Probe=()=>{const host=React.useRef<HTMLDivElement>(null),affordance=React.useRef<HTMLDivElement>(null);const area=useChromePanelSafeArea({hostRef:host,affordanceRef:affordance,anchor:"top-left",yieldAxis:"either",priorityPane:priority});return <div ref={node=>{host.current=node;if(node)node.getBoundingClientRect=()=>{reads++;return rect(fixture.host);};}}><div data-offset={area.inlinePx} ref={node=>{affordance.current=node;if(node)node.getBoundingClientRect=()=>rect(fixture.affordance);}}/></div>;};
 const view=render(<Probe/>);expect(reads).toBeGreaterThan(0);const ro=resizes.find(row=>row.targets.has(priority))!,mo=mutations.find(row=>row.target===priority)!;expect(ro).toBeTruthy();expect(mo).toBeTruthy();const before=reads;
 act(()=>{for(let i=0;i<fixture.notifications;i++)ro.callback([],{} as ResizeObserver);mo.callback([],{} as MutationObserver);window.dispatchEvent(new Event("resize"));});expect(reads).toBe(before);
 act(()=>{for(const frame of [...frames.values()])frame(0);});expect(reads).toBe(before+1);
 act(()=>ro.callback([],{} as ResizeObserver));const pending=[...frames.values()];view.unmount();const after=reads;act(()=>{for(const frame of pending)frame(1);});expect(reads).toBe(after);
});
