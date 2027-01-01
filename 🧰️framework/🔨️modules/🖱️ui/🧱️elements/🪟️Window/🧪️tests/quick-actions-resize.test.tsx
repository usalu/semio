import * as React from "react";
import { act, cleanup, render } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { Window } from "../🟦️.tsx";
import fixture from "./🧫️fixtures/quick-actions-resize.json";

afterEach(()=>{cleanup();vi.restoreAllMocks();vi.unstubAllGlobals();});
it("coalesces quick action resize writes and retires a pending frame",()=>{
 let width=fixture.initialWidth, next=0;const frames=new Map<number,FrameRequestCallback>();
 const observers:{callback:ResizeObserverCallback;targets:Set<Element>}[]=[];
 class Observer { row:{callback:ResizeObserverCallback;targets:Set<Element>};constructor(callback:ResizeObserverCallback){this.row={callback,targets:new Set()};observers.push(this.row);}observe(target:Element){this.row.targets.add(target);}unobserve(target:Element){this.row.targets.delete(target);}disconnect(){this.row.targets.clear();} }
 vi.stubGlobal("ResizeObserver",Observer);vi.stubGlobal("requestAnimationFrame",(callback:FrameRequestCallback)=>{const id=++next;frames.set(id,time=>{frames.delete(id);callback(time);});return id;});vi.stubGlobal("cancelAnimationFrame",(id:number)=>frames.delete(id));
 vi.spyOn(HTMLElement.prototype,"getBoundingClientRect").mockImplementation(function(this:HTMLElement){return new DOMRect(0,0,this.dataset.slot==="window-engagement-quick-actions"?width:500,400);});
 const writes=vi.spyOn(CSSStyleDeclaration.prototype,"setProperty"),removals=vi.spyOn(CSSStyleDeclaration.prototype,"removeProperty");
 const view=render(<Window id="resize" engagement={{options:[{id:"quick",label:"Quick",onPress:()=>{}}]}}><div>Body</div></Window>);
 const body=view.container.querySelector<HTMLElement>("[data-slot=window-body]")!,quick=view.container.querySelector<HTMLElement>("[data-slot=window-engagement-quick-actions]")!;
 expect(body.style.getPropertyValue("--window-quick-actions-width")).toBe(`${fixture.initialWidth}px`);
 const observer=observers.find(row=>row.targets.has(body)&&row.targets.has(quick))!;expect(observer).toBeTruthy();
 const count=()=>writes.mock.calls.filter(call=>call[0]==="--window-quick-actions-width"&&call.length===2).length;
 const before=count();width=fixture.changedWidth;act(()=>{for(let i=0;i<fixture.burst;i++)observer.callback([],{} as ResizeObserver);});
 expect(count()).toBe(before);const queued=[...frames.values()];act(()=>{for(const run of queued)run(0);});expect(body.style.getPropertyValue("--window-quick-actions-width")).toBe(`${fixture.changedWidth}px`);expect(count()).toBe(before+1);
 act(()=>observer.callback([],{} as ResizeObserver));const after=[...frames.values()];view.unmount();const done=count();act(()=>{for(const run of after)run(1);});expect(count()).toBe(done);
});

it("measures bottom dock clearance after a burst of body resize delivery", () => {
  const frames = new Map<number, FrameRequestCallback>();
  const observers: { callback: ResizeObserverCallback; targets: Set<Element> }[] = [];
  let next = 0, bodyReads = 0;
  class Observer {
    readonly row;
    constructor(callback: ResizeObserverCallback) {
      this.row = { callback, targets: new Set<Element>() };
      observers.push(this.row);
    }
    observe(target: Element) { this.row.targets.add(target); }
    unobserve(target: Element) { this.row.targets.delete(target); }
    disconnect() { this.row.targets.clear(); }
  }
  vi.stubGlobal("ResizeObserver", Observer);
  vi.stubGlobal("requestAnimationFrame", (callback: FrameRequestCallback) => { frames.set(++next, callback); return next; });
  vi.stubGlobal("cancelAnimationFrame", (id: number) => frames.delete(id));
  vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockImplementation(function(this: HTMLElement) {
    if (this.dataset.slot === "window-body") bodyReads++;
    return new DOMRect(0, 0, 500, 400);
  });
  const view = render(<Window id="dock-resize"><div>Body</div></Window>);
  const body = view.container.querySelector<HTMLElement>("[data-slot=window-body]")!;
  const observer = observers.find(row => row.targets.size === 1 && row.targets.has(body))!;
  expect(observer).toBeTruthy();
  act(() => { for (const [id, callback] of [...frames]) { frames.delete(id); callback(0); } });
  const before = bodyReads;
  act(() => { for (let index = 0; index < fixture.burst; index++) observer.callback([], {} as ResizeObserver); });
  expect(bodyReads).toBe(before);
  expect(frames.size).toBe(1);
  act(() => { for (const [id, callback] of [...frames]) { frames.delete(id); callback(1); } });
  expect(bodyReads).toBe(before + 1);
  act(() => observer.callback([], {} as ResizeObserver));
  view.unmount();
  expect(frames.size).toBe(0);
});
