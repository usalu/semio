import {expect,mock,test} from "bun:test";
import {resolve,join} from "node:path";
import {readFileSync} from "node:fs";
import {JSDOM} from "jsdom";
import React,{act} from "react";
import {createRoot} from "react-dom/client";
const root=import.meta.dir, gen=join(root,"\u{1f5d1}\uFE0Fgenerated");const bytes=readFileSync(join(gen,"bim-release-review-r06.json"));const review=JSON.parse(bytes.toString());const row=review.changes.find((r:any)=>r.path.includes("Canvas2dHost/\u{1f333}\uFE0Foutline/\u{1f7e6}\uFE0F.tsx"));const source=readFileSync(join(gen,"sheet-objects",row.after),"utf8"),modulePath=resolve(row.path);let locale="en";
const {SharedBorderRow}=await import(resolve("\u{1f9f0}\uFE0Fframework/\u{1f528}\uFE0Fmodules/\u{1f5b1}\uFE0Fui/\u{1f9f1}\uFE0Felements/\u{1faa2}\uFE0FSharedBorderRow/\u{1f7e6}\uFE0F.tsx"));
mock.module("@semio-tech/ui-react",()=>({SharedBorderRow,useTranslation:()=>({i18n:{language:locale}}),windowChromeScrollClearanceVar:"--clearance"}));mock.module("@semio-tech/framework",()=>({canvas2dLayerRecords:()=>[]}));
Bun.plugin({name:"r06 focus audit",setup(builder){const name=modulePath.replace(/[.*+?^${}()|[]\]/g,"\$&");builder.onLoad({filter:new RegExp("^"+name+"$")},()=>({contents:source,loader:"tsx"}));}});
const {SelectionOutlineV1}=await import(modulePath);
test("r06 disappearance drops focused outline without invoking viewport fallback",async()=>{
 expect(Bun.SHA256.hash(bytes,"hex")).toBe("2a279c69cff404baf5194c539f3c4ceeb895da8da3a3d15e7d344f3ea4544d76");expect(Bun.SHA256.hash(source,"hex")).toBe("dc196ea0b284caab3204043fea88e2cbb076a3aa4d94d9c5c9f02a3b99fd67c7");
 const dom=new JSDOM("<!doctype html><html><body><button id=viewport>Canvas</button><div id=app></div></body></html>");const globals=["window","document","navigator","Node","Element","HTMLElement","Event","KeyboardEvent"];const old=new Map([...globals,"IS_REACT_ACT_ENVIRONMENT"].map(n=>[n,Object.getOwnPropertyDescriptor(globalThis,n)]));for(const n of globals)Object.defineProperty(globalThis,n,{value:Reflect.get(dom.window,n),configurable:true,writable:true});Object.defineProperty(globalThis,"IS_REACT_ACT_ENVIRONMENT",{value:true,configurable:true});
 const app=createRoot(document.getElementById("app")!);let leaves=0;const onLeave=()=>{leaves++;document.getElementById("viewport")!.focus()};
 try{for(const lang of ["en","de"]){locale=lang;const outline={mode:"mixed",label:lang==="de"?"Bauteile":"Elements",hint:"",domainId:"elements",total:1,offset:0,before:null,after:null,summary:"",page:{anchor:"a",action:"page",step:64},rows:[{id:"a",label:"A",selected:false,granularity:"wall"}]};
 await act(async()=>app.render(React.createElement(SelectionOutlineV1,{key:lang,outline,onAction(){},onLeave})));const list=document.querySelector<HTMLElement>("[role=listbox]")!;await act(async()=>list.focus());expect(document.activeElement).toBe(list);
 await act(async()=>app.render(React.createElement(SelectionOutlineV1,{key:lang,outline:null,onAction(){},onLeave})));expect(document.querySelector("[role=listbox]")).toBeNull();expect(document.activeElement).toBe(document.body);expect(leaves).toBe(0);
 }}finally{await act(async()=>app.unmount());for(const [n,v] of old){if(v)Object.defineProperty(globalThis,n,v);else Reflect.deleteProperty(globalThis,n)}dom.window.close()}
});
