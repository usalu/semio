import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import {JSDOM} from "jsdom";
import {readFileSync} from "node:fs";
import * as React from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⚛️react-port/🟦️.ts";
import {act} from "react";
import {createRoot} from "react-dom/client";
import {renderToStaticMarkup} from "react-dom/server";
import {BlockPalette, PALETTE_DRAG_MIME} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧩️BlockListHost/🗃️palette/🟦️.tsx";
const data=JSON.parse(readFileSync(new URL("./block-palette-cases.json",import.meta.url),"utf8"));
test("palette keeps authored order, grouping, and target availability",()=>{
 const db=new Database(":memory:");try {
  db.run("CREATE TABLE entries (position INTEGER, kind TEXT, grp TEXT)");data.entries.forEach((v:any,i:number)=>db.run("INSERT INTO entries VALUES (?,?,?)",[i,v.blockKind,v.group??null]));
  const expected=db.query("SELECT kind FROM entries ORDER BY position").all().map((r:any)=>r.kind);
  expect(PALETTE_DRAG_MIME).toBe(data.mime);
  for(const enabled of [true,false]){
   const html=renderToStaticMarkup(React.createElement(BlockPalette,{palette:data.entries,targetStepId:enabled?data.target:undefined,onAdd:()=>{}}));const dom=new JSDOM(html);
   const buttons=[...dom.window.document.querySelectorAll<HTMLButtonElement>("button[data-block-kind]")];
   expect(buttons.map(b=>b.dataset.blockKind)).toEqual(expected);expect(buttons.every(b=>b.disabled===!enabled)).toBe(true);
   expect([...dom.window.document.querySelectorAll('[role="group"]')].map(e=>e.textContent?.trim())).toHaveLength(2);
   expect(buttons.map(b=>b.getAttribute("aria-label"))).toEqual(data.entries.map((v:any)=>v.label));dom.window.close();
  }
  expect(renderToStaticMarkup(React.createElement(BlockPalette,{palette:[],targetStepId:data.target,onAdd:()=>{}}))).toBe("");
 }finally{db.close();}
});

test("palette activates the addressed block by click and keyboard", async()=>{
 const dom=new JSDOM("<div id=app></div>",{url:"https://example.test/"});const w=dom.window;
 const previous={window:globalThis.window,document:globalThis.document,Element:globalThis.Element,HTMLElement:globalThis.HTMLElement,IS_REACT_ACT_ENVIRONMENT:(globalThis as any).IS_REACT_ACT_ENVIRONMENT};
 Object.assign(globalThis,{window:w,document:w.document,Element:w.Element,HTMLElement:w.HTMLElement,IS_REACT_ACT_ENVIRONMENT:true});
 const actions:string[][]=[];const root=createRoot(w.document.getElementById("app")!);
 try{
  await act(async()=>root.render(React.createElement(BlockPalette,{palette:data.entries,targetStepId:data.target,onAdd:(...args:string[])=>actions.push(args)})));
  const button=w.document.querySelector<HTMLButtonElement>('button[data-block-kind="text"]')!;
  await act(async()=>{button.dispatchEvent(new w.MouseEvent("click",{bubbles:true}));button.dispatchEvent(new w.KeyboardEvent("keydown",{key:"Enter",bubbles:true,cancelable:true}));button.dispatchEvent(new w.KeyboardEvent("keydown",{key:"Enter",repeat:true,bubbles:true,cancelable:true}));button.dispatchEvent(new w.KeyboardEvent("keydown",{key:" ",isComposing:true,bubbles:true,cancelable:true}));});
  expect(actions).toEqual([[data.target,"text"],[data.target,"text"]]);
  const transfer={entries:[] as string[][],effectAllowed:"",setData(type:string,value:string){this.entries.push([type,value]);}};
  const drag=new w.Event("dragstart",{bubbles:true,cancelable:true});Object.defineProperty(drag,"dataTransfer",{value:transfer});await act(async()=>button.closest('[data-slot="shared-border-row"]')!.dispatchEvent(drag));
  expect(transfer.entries).toEqual([[data.mime,"text"]]);expect(transfer.effectAllowed).toBe("copy");
  await act(async()=>root.render(React.createElement(BlockPalette,{palette:data.entries,targetStepId:undefined,onAdd:(...args:string[])=>actions.push(args)})));
  const disabled=w.document.querySelector<HTMLButtonElement>('button[data-block-kind="text"]')!;expect(disabled.disabled).toBe(true);await act(async()=>disabled.click());expect(actions).toHaveLength(2);
 }finally{await act(async()=>root.unmount());Object.assign(globalThis,previous);w.close();}
});
