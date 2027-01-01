import { expect, mock, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { Database } from "bun:sqlite";
import { JSDOM } from "jsdom";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import vectors from "./bim-outline-page-outcome.vectors.json";

const generated=join(import.meta.dirname,"🗑️generated"), beforePin="4aec834e06eebcb81b75ce47d199b281ddde2b678f3195f6561ab2353d7b6fb3";
const review=JSON.parse(readFileSync(join(generated,"bim-release-review-r07.json"),"utf8"));
const outline=review.changes.find((row:{path:string})=>row.path.includes("Canvas2dHost/🌳️outline/"));
const exact=await Bun.file(join(import.meta.dirname,"bim-outline-page-outcome-review.json")).exists() &&
  !process.env.SEMIO_BIM_OUTLINE_OUTCOME_PREIMAGE
  ? JSON.parse(readFileSync(join(import.meta.dirname,"bim-outline-page-outcome-review.json"),"utf8")).changes[0].after
  : beforePin;
const source=readFileSync(join(generated,"sheet-objects",exact),"utf8"), modulePath=resolve(outline.path);
let language="en";

const {SharedBorderRow}=await import(resolve("🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪢️SharedBorderRow/🟦️.tsx"));
mock.module("@semio-tech/ui-react",()=>({SharedBorderRow,useTranslation:()=>({i18n:{language}}),windowChromeScrollClearanceVar:"--clearance"}));
mock.module("@semio-tech/framework",()=>({canvas2dLayerRecords:()=>[]}));
Bun.plugin({name:"BIM outline page receipt",setup(builder){
  const escaped=modulePath.replace(/[.*+?^${}()|[\]\\]/g,"\\$&");
  builder.onLoad({filter:new RegExp("^"+escaped+"$")},()=>({contents:source,loader:"tsx"}));
}});
const {SelectionOutlineV1}=await import(modulePath);

test("only an applied outline page retains the requested keyboard target",async()=>{
  expect(outline.after).toBe(beforePin);
  expect(Bun.SHA256.hash(source,"hex")).toBe(exact);
  const dom=new JSDOM("<!doctype html><html><body><div id=app></div></body></html>");
  const globals=["window","document","navigator","Node","Element","HTMLElement","Event","KeyboardEvent","IS_REACT_ACT_ENVIRONMENT"];
  const previous=new Map(globals.map(name=>[name,Object.getOwnPropertyDescriptor(globalThis,name)]));
  for(const name of globals)Object.defineProperty(globalThis,name,{value:name==="IS_REACT_ACT_ENVIRONMENT"?true:Reflect.get(dom.window,name),configurable:true,writable:true});
  using db=new Database(":memory:");
  const oracle=db.query("select case when ?1='applied' then 'b' else 'a' end as focus");
  try{
    for(const locale of ["en","de"])for(const row of vectors){
      language=locale;
      const root=createRoot(document.getElementById("app")!);
      try{
        const page={anchor:"fixed",action:"page",step:2,earlier:"Previous",later:"Next"};
        const rows=(...ids:string[])=>ids.map(id=>({id,label:id,selected:false,granularity:"wall"}));
        const outline={mode:"mixed",label:locale==="de"?"Bauteile":"Elements",hint:"",domainId:"elements",total:4,offset:2,before:"b",after:null,summary:"",page,rows:rows("c","d")};
        const render=(value:unknown)=>React.createElement(SelectionOutlineV1,{outline:value,onAction:()=>Promise.resolve(row.outcome),onLeave(){}});
        await act(async()=>root.render(render(outline)));
        const list=document.querySelector<HTMLElement>("[role=listbox]")!;
        await act(async()=>list.focus());
        await act(async()=>list.dispatchEvent(new KeyboardEvent("keydown",{key:"PageUp",bubbles:true,cancelable:true})));
        await act(async()=>root.render(render({...outline,offset:0,before:null,after:"c",rows:rows("a","b")})));
        expect(oracle.get(row.outcome.kind)).toEqual({focus:row.focus});
        expect(document.getElementById(list.getAttribute("aria-activedescendant")!)?.getAttribute("data-outline-target")).toBe(row.focus);
      }finally{await act(async()=>root.unmount());}
    }
  }finally{
    for(const [name,descriptor] of previous){if(descriptor)Object.defineProperty(globalThis,name,descriptor);else Reflect.deleteProperty(globalThis,name);}
    dom.window.close();
  }
});
