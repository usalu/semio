// @vitest-environment jsdom
import * as React from "react";
import { act, cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { useOverflowTabStop, useScrollFocus } from "./focus.ts";
import fixture from "./overflow-focus.cases.json";
import oracleCases from "./🧪️tests/overflow-cases.json";
import { Scrollable } from "./🟦️.tsx";
import { SharedBorderRow } from "../🪢️SharedBorderRow/🟦️.tsx";

type Axis="vertical"|"horizontal"|"both";
let notifies:Array<()=>void>=[];
class Resize { constructor(callback:ResizeObserverCallback){notifies.push(()=>callback([],this as unknown as ResizeObserver));} observe(){} unobserve(){} disconnect(){} }
function Subject({axis="vertical",tabIndex,tag="div"}:{axis?:Axis;tabIndex?:number;tag?:"div"|"section"}) {
 const ref=React.useRef<HTMLElement>(null);useScrollFocus(ref);useOverflowTabStop(ref,axis,tabIndex,tag);const Tag=tag;return <><button>Before</button><Tag ref={ref as React.Ref<HTMLDivElement>} data-testid="port" tabIndex={tabIndex}><span>Contents</span></Tag><button>After</button></>;
}
function dimensions(port:HTMLElement,row:{scrollWidth:number;clientWidth:number;scrollHeight:number;clientHeight:number}){for(const [key,value] of Object.entries(row))Object.defineProperty(port,key,{configurable:true,value});act(()=>notifies.forEach(notify=>notify()));}
afterEach(()=>{cleanup();vi.unstubAllGlobals();notifies=[];});
describe("overflow keyboard access",()=>{
 it("mounts both shared scroller owners",()=>{vi.stubGlobal("ResizeObserver",Resize);const view=render(<><Scrollable data-testid="real-scrollable">content</Scrollable><SharedBorderRow scrollable data-testid="real-row"><span>row</span></SharedBorderRow></>);const port=view.getByTestId("real-scrollable"),row=view.getByTestId("real-row");dimensions(port,{scrollWidth:100,clientWidth:100,scrollHeight:120,clientHeight:100});expect(port.tabIndex).toBe(0);dimensions(row,{scrollWidth:120,clientWidth:100,scrollHeight:100,clientHeight:100});expect(row.tabIndex).toBe(0);});
 it.each(fixture.cases)("follows $axis overflow",(row)=>{vi.stubGlobal("ResizeObserver",Resize);render(<Subject axis={row.axis as Axis}/>);const port=screen.getByTestId("port");dimensions(port,row);expect(port.getAttribute("tabindex")).toBe(row.expected?"0":null);});
 it.each(oracleCases)("matches the independent $axis overflow fixture",row=>{vi.stubGlobal("ResizeObserver",Resize);render(<Subject axis={row.axis as Axis}/>);const port=screen.getByTestId("port");dimensions(port,{scrollWidth:row.scrollWidth,clientWidth:row.width,scrollHeight:row.scrollHeight,clientHeight:row.height});expect(port.getAttribute("tabindex")).toBe(row.expected?"0":null);});
 it("updates after content changes without a resize observer",async()=>{vi.stubGlobal("ResizeObserver",undefined);render(<Subject/>);const port=screen.getByTestId("port");Object.defineProperty(port,"scrollHeight",{configurable:true,value:120});Object.defineProperty(port,"clientHeight",{configurable:true,value:100});port.appendChild(document.createElement("span"));await waitFor(()=>expect(port.tabIndex).toBe(0));});
 it("preserves explicit tab stops and updates when overflow disappears",async()=>{vi.stubGlobal("ResizeObserver",Resize);const view=render(<Subject/>);let port=screen.getByTestId("port");dimensions(port,{scrollWidth:100,clientWidth:100,scrollHeight:120,clientHeight:100});expect(port.tabIndex).toBe(0);const user=userEvent.setup();await user.tab();expect(document.activeElement).toBe(screen.getByText("Before"));await user.tab();expect(document.activeElement).toBe(port);view.rerender(<Subject tabIndex={-1}/>);expect(port.getAttribute("tabindex")).toBe("-1");view.rerender(<Subject tabIndex={0}/>);expect(port.getAttribute("tabindex")).toBe("0");view.rerender(<Subject/>);dimensions(port,{scrollWidth:100,clientWidth:100,scrollHeight:100,clientHeight:100});expect(port.hasAttribute("tabindex")).toBe(false);view.rerender(<Subject tag="section"/>);port=screen.getByTestId("port");dimensions(port,{scrollWidth:100,clientWidth:100,scrollHeight:120,clientHeight:100});expect(port.tabIndex).toBe(0);});
});
