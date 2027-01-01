import {expect,mock,test} from "bun:test";
import {resolve,join} from "node:path";
import {readFileSync} from "node:fs";
import {JSDOM} from "jsdom";
import {Database} from "bun:sqlite";
import React,{act} from "react";
import {createRoot} from "react-dom/client";
const root=import.meta.dir,gen=join(root,"\u{1f5d1}\uFE0Fgenerated"),bytes=readFileSync(join(gen,"bim-release-review-r07.json")),review=JSON.parse(bytes.toString()),row=review.changes.find((r:any)=>r.path.includes("Canvas2dHost/\u{1f333}\uFE0Foutline/\u{1f7e6}\uFE0F.tsx")),source=readFileSync(join(gen,"sheet-objects",row.after),"utf8"),modulePath=resolve(row.path);let locale="en";
const {SharedBorderRow}=await import(resolve("\u{1f9f0}\uFE0Fframework/\u{1f528}\uFE0Fmodules/\u{1f5b1}\uFE0Fui/\u{1f9f1}\uFE0Felements/\u{1faa2}\uFE0FSharedBorderRow/\u{1f7e6}\uFE0F.tsx"));mock.module("@semio-tech/ui-react",()=>({SharedBorderRow,useTranslation:()=>({i18n:{language:locale}}),windowChromeScrollClearanceVar:"--clearance"}));mock.module("@semio-tech/framework",()=>({canvas2dLayerRecords:()=>[]}));
Bun.plugin({name:"r07 pending page audit",setup(builder){const name=modulePath.replace(/[.*+?^${}()|[]\]/g,"\$&");builder.onLoad({filter:new RegExp("^"+name+"$")},()=>({contents:source,loader:"tsx"}));}});const {SelectionOutlineV1}=await import(modulePath);
test("r07 old pending page blocks navigation after the outline anchor changes",async()=>{
 expect(Bun.SHA256.hash(bytes,"hex")).toBe("a2ff6304b80b3abf2077ea013ff586c4bca0a17047c31ea0583880dd0d44a199");expect(Bun.SHA256.hash(source,"hex")).toBe("4aec834e06eebcb81b75ce47d199b281ddde2b678f3195f6561ab2353d7b6fb3");
 const dom=new JSDOM("<!doctype html><html><body><div id=app></div></body></html>");const globals=["window","document","navigator","Node","Element","HTMLElement","Event","KeyboardEvent"],old=new Map([...globals,"IS_REACT_ACT_ENVIRONMENT"].map(n=>[n,Object.getOwnPropertyDescriptor(globalThis,n)]));for(const n of globals)Object.defineProperty(globalThis,n,{value:Reflect.get(dom.window,n),configurable:true,writable:true});Object.defineProperty(globalThis,"IS_REACT_ACT_ENVIRONMENT",{value:true,configurable:true});
 let app:any;try{for(const lang of ["en","de"]){locale=lang;app=createRoot(document.getElementById("app")!);let calls=0;const unresolved=new Promise<void>(()=>{});const onAction=()=>{calls++;return unresolved};const base={mode:"mixed",label:lang==="de"?"Bauteile":"Elements",hint:"",domainId:"elements",total:4,offset:0,before:null,after:"c",summary:"",page:{anchor:"old",action:"page",step:2,earlier:"Previous",later:"Next"},rows:[{id:"a",label:"A",selected:false,granularity:"wall"},{id:"b",label:"B",selected:false,granularity:"wall"}]};const render=(outline:any)=>React.createElement(SelectionOutlineV1,{outline,onAction,onLeave(){}});
 await act(async()=>app.render(render(base)));const list=document.querySelector<HTMLElement>("[role=listbox]")!;await act(async()=>list.focus());const active=()=>document.getElementById(list.getAttribute("aria-activedescendant")!)?.getAttribute("data-outline-target");
 const key=async(key:string)=>{const event=new KeyboardEvent("keydown",{key,bubbles:true,cancelable:true});await act(async()=>list.dispatchEvent(event));return event};
 expect((await key("PageDown")).defaultPrevented).toBe(true);expect(calls).toBe(1);expect(list.getAttribute("aria-busy")).toBe("true");
 await act(async()=>app.render(render({...base,page:{...base.page,anchor:"new"}})));expect(active()).toBe("a");const next=await key("ArrowDown");expect(next.defaultPrevented).toBe(true);expect(active()).toBe("a");expect(list.getAttribute("aria-busy")).toBe("true");
 await act(async()=>app.unmount());app=null;
 }}finally{if(app)await act(async()=>app.unmount());for(const [n,v] of old){if(v)Object.defineProperty(globalThis,n,v);else Reflect.deleteProperty(globalThis,n)}dom.window.close()}
});

test("conditional late old execution can replace the newer stored cursor",()=>{
 const by=(suffix:string)=>{const entry=review.changes.find((r:any)=>r.path.endsWith(suffix));const b=readFileSync(join(gen,"sheet-objects",entry.after));expect(Bun.SHA256.hash(b,"hex")).toBe(entry.after);return b.toString()};
 const page=by("\u{1f3ae}\uFE0Fcommands/\u{1f333}\uFE0Foutline-page/\u{1f980}\uFE0F.rs"), transient=by("\u{1fae7}\uFE0Ftransient/\u{1f980}\uFE0F.rs"), work=by("\u{1f5c3}\uFE0Fio-and-retained-commands/\u{1f980}\uFE0F.rs"), gesture=by("\u{1f9f5}\uFE0Fgestures/\u{1f980}\uFE0F.rs");
 expect(page).toContain("next.outline_anchor.clone_from(&payload.anchor)");expect(page).toContain("next.outline_offset = payload.offset");expect(page).not.toContain("outline_offset(&payload.anchor)");
 expect(work).toContain("owner.tick(before.generation())");expect(work).toContain("transient.stamped(&before, ctx.stepped, ctx.entry_ended, tick)");expect(gesture).toContain("self.tick = self.tick.max(seen) + 1");
 expect(transient).toContain("if base.outline_generation > self.outline_generation");expect(transient).toContain("if self.outline_anchor == anchor { usize::try_from(self.outline_offset).unwrap_or(0) } else { 0 }");
 const db=new Database(":memory:");try{db.run("CREATE TABLE publications(anchor TEXT,offset INTEGER,generation INTEGER)");db.run("INSERT INTO publications VALUES ('new',64,7),('old',64,8)");const result=db.query("SELECT anchor, offset, CASE WHEN anchor='new' THEN offset ELSE 0 END AS visible_offset FROM publications ORDER BY generation DESC LIMIT 1").get();expect(result).toEqual({anchor:"old",offset:64,visible_offset:0});}finally{db.close()}
});
