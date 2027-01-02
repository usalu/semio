import { JSDOM } from "jsdom";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
const dom=new JSDOM("<div id=surface><canvas></canvas></div>"),{window}=dom;globalThis.window=window;globalThis.document=window.document;globalThis.MouseEvent=window.MouseEvent;globalThis.Node=window.Node;
const path="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/👆️long-press/🟦️.ts";
const {attachTouchContextMenuV1}=await import(pathToFileURL(resolve(path)).href),host=document.querySelector("#surface"),canvas=host.querySelector("canvas");let menus=0;host.addEventListener("contextmenu",()=>menus++);
const detach=attachTouchContextMenuV1(host,{holdMs:10,slopPx:5});
function pointer(type,id){const e=new window.Event(type,{bubbles:true});for(const [k,v] of Object.entries({pointerType:"touch",pointerId:id,clientX:10,clientY:10}))Object.defineProperty(e,k,{value:v});canvas.dispatchEvent(e);}
pointer("pointerdown",1);window.dispatchEvent(new window.Event("blur"));await new Promise(r=>setTimeout(r,30));const afterBlur=menus;
pointer("pointerdown",2);await new Promise(r=>setTimeout(r,30));const afterNext=menus;detach();
console.log(JSON.stringify({afterBlur,afterNext,expectedAfterBlur:0,expectedAfterNext:1}));if(afterBlur!==0||afterNext!==1)process.exitCode=1;
