import { readFileSync } from "node:fs";
import { describe,it,expect } from "vitest";
import {editorMenuKey,editorMenuAnchor} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⌨️editor-input/menu.ts";
import {graphKeyIntent} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/⌨️keymap/🟦️.ts";
const f=JSON.parse(readFileSync("/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🆚️diff-view-produced-surface/review.json","utf8"));
describe("editor menu input",()=>{ it.each(f.shortcuts)("shares $key with graph dispatch",({opens,...event}:any)=>{ expect(editorMenuKey(event)).toBe(opens); expect(graphKeyIntent({...event,ctrlKey:!!event.ctrlKey,metaKey:!!event.metaKey,shiftKey:!!event.shiftKey,altKey:!!event.altKey})?.kind==="menu").toBe(opens); }); it("anchors to the center of the owning surface",()=>{const {x,y,width,height}=f.target; expect(editorMenuAnchor({getBoundingClientRect:()=>({left:x,top:y,width,height})} as any)).toEqual(f.anchor);});});
