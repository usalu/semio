import {expect,mock,test} from "bun:test";
import {resolve,join} from "node:path";
import {readFileSync} from "node:fs";
import {JSDOM} from "jsdom";
import React,{act} from "react";
import {createRoot} from "react-dom/client";
const root=import.meta.dir, gen=join(root,"\u{1f5d1}\uFE0Fgenerated"), reviewBytes=readFileSync(join(root,"bim-outline-modified-navigation-review.json"));
const review=JSON.parse(reviewBytes.toString()), row=review.changes[0], pre=process.env.BIM_OUTLINE_SHORTCUT_PREIMAGE==="1";
const source=readFileSync(join(gen,"sheet-objects",pre?row.before:row.after),"utf8"), modulePath=resolve(row.path);
const fixture=JSON.parse(readFileSync(join(root,"bim-outline-modified-navigation.vectors.json"),"utf8"));let locale="en";
const {SharedBorderRow}=await import(resolve("\u{1f9f0}\uFE0Fframework/\u{1f528}\uFE0Fmodules/\u{1f5b1}\uFE0Fui/\u{1f9f1}\uFE0Felements/\u{1faa2}\uFE0FSharedBorderRow/\u{1f7e6}\uFE0F.tsx"));
mock.module("@semio-tech/ui-react",()=>({SharedBorderRow,useTranslation:()=>({i18n:{language:locale}}),windowChromeScrollClearanceVar:"--clearance"}));
mock.module("@semio-tech/framework",()=>({canvas2dLayerRecords:()=>[]}));
Bun.plugin({name:"r05 outline input",setup(builder){const name=modulePath.replace(/[.*+?^${}()|[]\]/g,"\$&");builder.onLoad({filter:new RegExp("^"+name+"$")},()=>({contents:source,loader:"tsx"}));}});
const {SelectionOutlineV1}=await import(modulePath);
test("r05 source and staged correction are pinned",()=>{
 const anchor=readFileSync(join(gen,"bim-release-review-r05.json"));expect(Bun.SHA256.hash(anchor,"hex")).toBe("6dc7f6514cbb89c0ce20ce674da5fa0ada505bd9343679ee8ccc4da93ce10820");expect(JSON.parse(anchor.toString()).changes.find((r:any)=>r.path===row.path).after).toBe(row.before);expect(Bun.SHA256.hash(source,"hex")).toBe(pre?row.before:row.after);expect(Bun.SHA256.hash(reviewBytes,"hex")).toBe("0fc0aa758ebab22c0e86b63bb96a1384d55e6628c336762a9f5109bdece0807c");
});
test("modified navigation stays available to host shortcuts in English and German",async()=>{
 const dom=new JSDOM("<!doctype html><html><body><div id=app></div></body></html>");const globals=["window","document","navigator","Node","Element","HTMLElement","Event","KeyboardEvent"];
 const originals=new Map([...globals,"IS_REACT_ACT_ENVIRONMENT"].map(name=>[name,Object.getOwnPropertyDescriptor(globalThis,name)]));for(const name of globals)Object.defineProperty(globalThis,name,{value:Reflect.get(dom.window,name),configurable:true,writable:true});Object.defineProperty(globalThis,"IS_REACT_ACT_ENVIRONMENT",{value:true,configurable:true});
 const app=createRoot(document.getElementById("app")!);let actions=0;
 try{for(const lang of fixture.locales){locale=lang;const outline={mode:"mixed",label:lang==="de"?"Bauteile":"Elements",hint:"",domainId:"elements",total:2,offset:0,before:null,after:null,summary:"",page:{anchor:"a",action:"page",step:64},rows:[{id:"a",label:"A",selected:false,granularity:"wall"},{id:"b",label:"B",selected:false,granularity:"wall"}]};
  await act(async()=>app.render(React.createElement(SelectionOutlineV1,{key:lang,outline,onAction(){actions++},onLeave(){}})));
  const list=document.querySelector<HTMLElement>("[role=listbox]")!;await act(async()=>list.focus());const active=()=>document.getElementById(list.getAttribute("aria-activedescendant")!)?.getAttribute("data-outline-target");expect(active()).toBe("a");
  for(const vector of fixture.keys){const e=new KeyboardEvent("keydown",{...vector,bubbles:true,cancelable:true});await act(async()=>list.dispatchEvent(e));expect(e.defaultPrevented,lang+" "+vector.key).toBe(false);expect(active()).toBe("a");}
  const plain=new KeyboardEvent("keydown",{key:"ArrowDown",bubbles:true,cancelable:true});await act(async()=>list.dispatchEvent(plain));expect(plain.defaultPrevented).toBe(true);expect(active()).toBe("b");
  const composing=new KeyboardEvent("keydown",{key:"Home",isComposing:true,bubbles:true,cancelable:true});await act(async()=>list.dispatchEvent(composing));expect(composing.defaultPrevented).toBe(false);expect(active()).toBe("b");
  const altGraph=new KeyboardEvent("keydown",{key:"a",ctrlKey:true,altKey:true,bubbles:true,cancelable:true});Object.defineProperty(altGraph,"getModifierState",{value:(name:string)=>name==="AltGraph"});await act(async()=>list.dispatchEvent(altGraph));expect(altGraph.defaultPrevented).toBe(true);expect(active()).toBe("a");
 }expect(actions).toBe(0)}finally{await act(async()=>app.unmount());for(const [name,value] of originals){if(value)Object.defineProperty(globalThis,name,value);else Reflect.deleteProperty(globalThis,name)}dom.window.close()}
});
