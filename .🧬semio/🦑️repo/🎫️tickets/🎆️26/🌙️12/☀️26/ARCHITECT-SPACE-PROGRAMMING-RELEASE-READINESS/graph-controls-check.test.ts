import {test, expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import {JSDOM} from "jsdom";
import {act} from "react";
import {createRoot} from "react-dom/client";
import * as React from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⚛️react-port/🟦️.ts";
import {GraphControls} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🎛️controls/🟦️.tsx";
test("graph controls isolate gestures and retain accessible children",async()=>{
 const rows=JSON.parse(readFileSync(new URL("./graph-controls-cases.json",import.meta.url),"utf8"));const dom=new JSDOM("<div id=app></div>",{url:"https://example.test/"}),w=dom.window;
 const old={window:globalThis.window,document:globalThis.document,Element:globalThis.Element,HTMLElement:globalThis.HTMLElement,IS_REACT_ACT_ENVIRONMENT:(globalThis as any).IS_REACT_ACT_ENVIRONMENT};Object.assign(globalThis,{window:w,document:w.document,Element:w.Element,HTMLElement:w.HTMLElement,IS_REACT_ACT_ENVIRONMENT:true});
 const root=createRoot(w.document.getElementById("app")!);let clicks=0;const db=new Database(":memory:");try {
  await act(async()=>root.render(React.createElement(GraphControls,null,React.createElement("button",{onClick:()=>clicks++,"aria-label":"Fit graph"},"Fit"))));
  const shell=w.document.querySelector<HTMLElement>('[data-graph-controls]')!,button=shell.querySelector<HTMLButtonElement>("button")!;expect(button.getAttribute("aria-label")).toBe("Fit graph");expect(shell.style.position).toBe("absolute");
  const oracle=db.query("SELECT CASE WHEN ? IN ('pointerdown','dblclick','wheel') THEN 0 ELSE 1 END AS bubbles");
  for(const row of rows){let observed=0;w.document.addEventListener(row.event,()=>observed++,{once:true});await act(async()=>button.dispatchEvent(new w.Event(row.event,{bubbles:true,cancelable:true})));expect(Boolean((oracle.get(row.event) as {bubbles:number}).bubbles)).toBe(row.bubbles);expect(observed>0).toBe(row.bubbles);}
  expect(clicks).toBe(1);
 }finally{db.close();await act(async()=>root.unmount());Object.assign(globalThis,old);w.close();}
});
