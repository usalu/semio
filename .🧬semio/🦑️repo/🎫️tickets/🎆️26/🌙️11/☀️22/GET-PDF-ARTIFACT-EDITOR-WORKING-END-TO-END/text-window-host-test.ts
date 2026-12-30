import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { textWindow, type Intent } from "./text-window-slice.ts";
import { handleTreeKeyDownV1 } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/⌨️roving/🟦️.ts";
import { retainTreeWindowFocus } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🎯️focus/🟦️.ts";
const {JSDOM}=createRequire(process.cwd()+"/package.json")("jsdom");
const dom=new JSDOM("<!doctype html><body></body>",{pretendToBeVisual:true});
Object.assign(globalThis,{window:dom.window,document:dom.window.document,Node:dom.window.Node,HTMLElement:dom.window.HTMLElement,MutationObserver:dom.window.MutationObserver});
dom.window.HTMLElement.prototype.scrollIntoView=function(){};
const fixture=JSON.parse(readFileSync(new URL("./text-window-cases.json",import.meta.url),"utf8"));
const page=fixture.pages.find(p=>p.id==="dense");
for(const locale of fixture.locales){
 const calls:Intent[]=[],model=textWindow(page.objects,locale,0,0,103,false,x=>calls.push(x));
 for(const obj of page.objects.filter(o=>o.link)){
  const select=model.logical.findIndex(r=>r.intent?.kind==="select"&&r.intent.object===obj.id);
  assert.equal(model.logical[select+1]?.intent?.kind,"follow");
  const first=textWindow(page.objects,locale,select,1,103,false,x=>calls.push(x));
  const next=textWindow(page.objects,locale,select+1,1,103,false,x=>calls.push(x));
  document.body.innerHTML='<div role="tree"><div data-tree-window-path="pdf-text" data-tree-window-total="'+model.logical.length+'" data-tree-window-offset="'+select+'" data-tree-window-length="1"><div data-tree-window-spacer="trailing"></div></div></div>';
  const root=document.querySelector('[role="tree"]')!,owner=root.querySelector('[data-tree-window-path]')!;
  function row(item:any,index:number){const el=document.createElement("div");el.setAttribute("role","treeitem");el.setAttribute("aria-level","1");el.setAttribute("data-tree-window-row",String(index));el.setAttribute("aria-posinset",String(index+1));el.setAttribute("aria-setsize",String(model.logical.length));el.textContent=String(item.label);el.addEventListener("click",()=>item.onClick?.(undefined,undefined));return el;}
  const current=row(first.section.items![0],select);current.setAttribute("tabindex","0");owner.prepend(current);
  const focus=retainTreeWindowFocus(root as HTMLElement),requests:number[]=[];
  root.addEventListener("keydown",event=>handleTreeKeyDownV1(root,event as KeyboardEvent,(node,pos)=>{requests.push(pos);return focus.seek(node,pos);}));
  current.focus();current.dispatchEvent(new dom.window.KeyboardEvent("keydown",{key:"Enter",bubbles:true}));
  current.dispatchEvent(new dom.window.KeyboardEvent("keydown",{key:"ArrowDown",bubbles:true}));
  assert.deepEqual(requests,[select+2]);
  const follow=row(next.section.items![0],select+1);current.replaceWith(follow);
  await new Promise(resolve=>queueMicrotask(resolve));
  assert.equal(document.activeElement,follow);
  follow.dispatchEvent(new dom.window.KeyboardEvent("keydown",{key:"Enter",bubbles:true}));
  assert.deepEqual(calls.splice(0),[{kind:"select",object:obj.id},{kind:"follow",object:obj.id}]);
  focus.dispose();
 }
}
document.body.innerHTML='<div role="tree"><div data-tree-window-path="old" data-tree-window-total="5"><div role="treeitem" tabindex="0" data-tree-window-row="0" aria-posinset="1" aria-setsize="5">old</div><div data-tree-window-spacer="trailing"></div></div></div>';
const root=document.querySelector('[role="tree"]')!,old=root.querySelector('[data-tree-window-path]')! as HTMLElement;
const oldRow=old.querySelector('[role="treeitem"]')! as HTMLElement;oldRow.focus();
const focus=retainTreeWindowFocus(root as HTMLElement);assert.equal(focus.seek(old,2),true);
const replacement=old.cloneNode(true) as HTMLElement;replacement.dataset.treeWindowPath="new";const replacementRow=replacement.querySelector('[role="treeitem"]')!;replacementRow.setAttribute("aria-posinset","2");replacementRow.setAttribute("data-tree-window-row","1");old.replaceWith(replacement);
await new Promise(resolve=>queueMicrotask(resolve));assert.notEqual(document.activeElement,replacementRow);focus.dispose();
console.log("real tree key/seek/focus model: two links across windows in EN/DE passed (jsdom)");
