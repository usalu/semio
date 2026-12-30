import {test,expect} from "bun:test";
import {JSDOM} from "jsdom";
import cases from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖥️Board2dHost/🧪️tests/🧩️component/keys.json";
import {applyBoardKey} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖥️Board2dHost/⌨️keyboard/🟦️.ts";
test("authored keyboard cases preserve ownership and default handling",()=>{
 const dom=new JSDOM("<!doctype html>"),w=dom.window; const old={Element:globalThis.Element,HTMLElement:globalThis.HTMLElement};Object.assign(globalThis,{Element:w.Element,HTMLElement:w.HTMLElement});
 try{for(const row of cases){const host=w.document.createElement("canvas"),pane=w.document.createElement("div");pane.dataset.slot="window";pane.append(host);
 const target=row.origin?w.document.createElement(row.origin==="dialog"||row.origin==="other"?"div":row.origin):host;
 if(row.origin==="dialog")target.setAttribute("role","dialog");if(row.origin==="other")target.dataset.slot="window";if(target!==host)pane.append(target);
 const event=new w.KeyboardEvent("keydown",{key:row.key,ctrlKey:row.modified,shiftKey:row.shift,isComposing:row.composing,cancelable:true});if(row.handled)event.preventDefault();target.dispatchEvent(event);
 const session={cancelAreaSelect:()=>row.changed,brushCycleCandidate:row.missing?undefined:()=>row.changed};
 expect(applyBoardKey(host,event as unknown as KeyboardEvent,session,row.hover,row.armed,row.menu),row.name).toBe(row.expected);
 expect(event.defaultPrevented,row.name).toBe(Boolean(row.handled)||row.expected!=="pass");
 }}finally{Object.assign(globalThis,old);w.close();}
});
