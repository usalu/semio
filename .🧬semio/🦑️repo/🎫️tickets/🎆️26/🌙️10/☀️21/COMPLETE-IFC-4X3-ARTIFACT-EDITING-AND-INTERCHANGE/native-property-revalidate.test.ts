/** 🧪 Synthetic owner snapshots exercise stale draft safety and localized controls. */
import {expect,test} from "bun:test";
import {JSDOM} from "jsdom";
import Ajv from "ajv";
import schema from "./native-property-revalidate.schema.json";
import cases from "./native-property-revalidate-cases.json";
import {createDraftRevalidationV1} from "./native-property-revalidate";
const turn=()=>new Promise<void>(resolve=>setTimeout(resolve,0));
const setup=(language:"en"|"de"="en")=>{
 const dom=new JSDOM('<label for="draft">Property</label><textarea id="draft"></textarea><button id="apply">Apply</button><div id="actions"></div><p id="status"></p>');
 const d=dom.window.document,input=d.querySelector("textarea")!,apply=d.querySelector("#apply") as HTMLButtonElement,actions=d.querySelector("#actions") as HTMLElement,status=d.querySelector("#status") as HTMLElement;
 let writes:any[]=[],current:any=structuredClone(cases.valid),live=true,discard=0;
 const port={async revalidate(){return structuredClone(current)},async write(revision:string,target:any,value:string){writes.push({revision,target,value})}};
 const ui=createDraftRevalidationV1({input,apply,actions,status,language,port,isCurrent:()=>live,onDiscard:()=>discard++,onApplied:()=>{}},cases.baseline,"Unsubmitted");
 return {dom,input,apply,actions,status,ui,writes,setCurrent:(v:any)=>current=v,retire:()=>live=false,discard:()=>discard};
};
test("neutral snapshots are schema validated and every identity change refuses",async()=>{
 const ajv=new Ajv({strict:true});expect(ajv.validate(schema,cases.baseline)).toBe(true);
 for(const bad of cases.invalid){
  const x=setup();x.setCurrent({...cases.valid,[bad.field]:bad.value});x.ui.markStale();
  (x.actions.querySelector('[data-action="revalidate"]') as HTMLButtonElement).click();await turn();
  expect(x.apply.disabled,bad.field).toBe(true);expect(x.input.value).toBe("Unsubmitted");expect(x.input.readOnly).toBe(true);x.ui.dispose();x.dom.window.close();
 }
});
test("fresh owner proof enables CAS at the new revision while preserving the draft",async()=>{
 const x=setup();x.ui.markStale();expect(x.apply.disabled).toBe(true);expect(x.input.readOnly).toBe(true);
 (x.actions.querySelector('[data-action="revalidate"]') as HTMLButtonElement).click();await turn();
 expect(x.input.value).toBe("Unsubmitted");expect(x.apply.disabled).toBe(false);x.apply.click();await turn();
 expect(x.writes).toEqual([{revision:"r2",target:{product:"219",relation:"1312",set:"1311",property:"1310"},value:"Unsubmitted"}]);x.ui.dispose();x.dom.window.close();
});
test("German choices preserve draft on refusal and discard only on explicit action",async()=>{
 const x=setup("de");x.setCurrent({...cases.valid,raw:"changed"});x.ui.markStale();
 expect(x.actions.textContent).toContain("Entwurf erneut prüfen");expect(x.actions.textContent).toContain("Entwurf verwerfen");
 (x.actions.querySelector('[data-action="revalidate"]') as HTMLButtonElement).click();await turn();
 expect(x.status.textContent).toContain("geändert");expect(x.discard()).toBe(0);
 (x.actions.querySelector('[data-action="discard"]') as HTMLButtonElement).click();expect(x.discard()).toBe(1);x.ui.dispose();x.dom.window.close();
});
test("retirement and late proof never enable Apply",async()=>{
 const x=setup();let resolve!:(v:any)=>void;const pending=new Promise<any>(r=>resolve=r);
 x.ui.markStale();x.ui.setPort({revalidate:()=>pending,write:async()=>{throw Error("unexpected")}});
 (x.actions.querySelector('[data-action="revalidate"]') as HTMLButtonElement).click();await turn();x.retire();resolve(cases.valid);await turn();
 expect(x.apply.disabled).toBe(true);expect(x.input.value).toBe("Unsubmitted");x.ui.dispose();x.dom.window.close();
});

test("an older reply cannot retire a newer proof",async()=>{
 const x=setup();let resolve!:(v:any)=>void;const pending=new Promise<any>(r=>resolve=r);
 x.ui.setPort({revalidate:()=>pending,write:async()=>{}});
 (x.actions.querySelector('[data-action="revalidate"]') as HTMLButtonElement).click();await turn();
 x.ui.setPort({revalidate:async()=>cases.valid,write:async()=>{}});
 (x.actions.querySelector('[data-action="revalidate"]') as HTMLButtonElement).click();await turn();
 expect(x.apply.disabled).toBe(false);resolve(cases.valid);await turn();
 expect(x.apply.disabled).toBe(false);expect(x.input.value).toBe("Unsubmitted");x.ui.dispose();x.dom.window.close();
});
test("a revision-CAS refusal retains the draft and prevents repeated write",async()=>{
 const x=setup();let attempts=0;
 x.ui.setPort({revalidate:async()=>cases.valid,write:async()=>{attempts++;throw Error("stale")}});
 (x.actions.querySelector('[data-action="revalidate"]') as HTMLButtonElement).click();await turn();x.apply.click();await turn();
 expect(x.apply.disabled).toBe(true);expect(x.input.value).toBe("Unsubmitted");x.apply.click();expect(attempts).toBe(1);x.ui.dispose();x.dom.window.close();
});
