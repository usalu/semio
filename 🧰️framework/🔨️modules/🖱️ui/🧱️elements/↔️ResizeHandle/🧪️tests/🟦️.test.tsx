import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { JSDOM } from "jsdom";
import Ajv from "ajv";
import * as React from "react";
import { createRoot } from "react-dom/client";
import { ResizeHandles } from "../🟦️.tsx";
import fixture from "./🔣️.json";
import schema from "./🧬️.json";

test("resize edges, pointer bounds and keyboard use the same accessible owner", async () => {
 expect(new Ajv().validate(schema, fixture)).toBe(true);
 const dom = new JSDOM("<!doctype html><html><body></body></html>");
 const priorWindow=globalThis.window, priorDocument=globalThis.document;
 Object.assign(globalThis, { window: dom.window, document: dom.window.document, IS_REACT_ACT_ENVIRONMENT: true });
 const db=new Database(":memory:");
 try { for(const row of fixture.cases) {
  const node=document.createElement("div"); document.body.appendChild(node); const root=createRoot(node); const changes:number[]=[], activity:boolean[]=[];
  await React.act(async()=>root.render(<ResizeHandles kind="pane" horizontal={row.anchor as "left"|"right"|"middle"} label="Sheet" controlId="sheet" size={row.size} minSize={200} maxSize={600} onSizeChange={value=>changes.push(value)} onActiveChange={active=>activity.push(active)} />));
  const handles=[...node.querySelectorAll<HTMLElement>('[role="separator"]')];
  expect(handles.map(handle=>handle.className.includes("left-0")?"left":"right")).toEqual(row.edges);
  expect(handles[0]!.getAttribute("aria-label")).toBe("Sheet");expect(handles[0]!.getAttribute("aria-controls")).toBe("sheet");
  const handle=handles[0]!;Object.assign(handle,{setPointerCapture:()=>{},hasPointerCapture:()=>true,releasePointerCapture:()=>{}});
  const pointer=(type:string,x:number)=>{const event=new dom.window.MouseEvent(type,{bubbles:true,clientX:x});Object.defineProperty(event,"pointerId",{value:1});handle.dispatchEvent(event);};
  await React.act(async()=>{pointer("pointerdown",0);pointer("pointermove",row.dx);pointer("pointerup",row.dx);});
  const sign=row.edges[0]==="right"?1:-1, factor=row.anchor==="middle"?2:1;
  const oracle=db.query<{value:number},[number,number,number,number]>("select min(600,max(200,?1+?2*?3*?4)) value").get(row.size,sign,factor,row.dx)!.value;
  expect(changes[0]).toBe(oracle);expect(changes[0]).toBe(row.expected);expect(activity).toEqual([true,false]);
  await React.act(async()=>handle.dispatchEvent(new dom.window.KeyboardEvent("keydown",{key:"End",bubbles:true})));
  expect(changes.at(-1)).toBe(600);
  await React.act(async()=>root.unmount());node.remove();
 }}finally{db.close();dom.window.close();Object.assign(globalThis,{window:priorWindow,document:priorDocument});}
});
