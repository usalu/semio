import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { JSDOM } from "jsdom";
import { readFileSync } from "node:fs";
import { editorWindowOwnsEvent, editorOwnsEscape, isEditableEventTarget } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⌨️editor-input/🟦️.ts";

test("editor window and escape ownership", () => {
 const dom = new JSDOM(`<div data-slot="window" data-active="true"><div id="host"><input id="input"><div id="menu" role="menu"></div></div></div><div data-slot="window"><div id="other"></div></div>`);
 const win = dom.window; Object.assign(globalThis, { Element:win.Element, HTMLElement:win.HTMLElement });
 const rows=JSON.parse(readFileSync(new URL("./editor-input-cases.json",import.meta.url),"utf8"));
 const db=new Database(":memory:");
 const oracle=db.query(`SELECT CASE WHEN ? = 0 AND ? != 'other' THEN 1 ELSE 0 END AS own, CASE WHEN ? = 0 AND ? != 'other' AND ? = 'Escape' AND ? = 0 AND ? NOT IN ('input','menu') THEN 1 ELSE 0 END AS escape_value`);
 try {
  const host=win.document.getElementById("host")!;
  for(const row of rows){
   const target=row.target === "body" ? win.document.body : win.document.getElementById(row.target)!;
   const event=new win.KeyboardEvent("keydown", {key:row.key,isComposing:row.composing,cancelable:true,bubbles:true});
   target.addEventListener("keydown", e=>{if(row.prevented)e.preventDefault(); const result=oracle.get(+row.prevented,row.target,+row.prevented,row.target,row.key,+row.composing,row.target) as {own:number,escape_value:number}; expect(Boolean(result.own)).toBe(row.window); expect(Boolean(result.escape_value)).toBe(row.escape); expect(editorWindowOwnsEvent(host,e)).toBe(row.window);expect(editorOwnsEscape(host,e as unknown as KeyboardEvent)).toBe(row.escape);},{once:true});
   target.dispatchEvent(event);
  }
  expect(isEditableEventTarget(win.document.getElementById("input"))).toBe(true);
  expect(isEditableEventTarget(host)).toBe(false);
 } finally { db.close();dom.window.close(); }
});
