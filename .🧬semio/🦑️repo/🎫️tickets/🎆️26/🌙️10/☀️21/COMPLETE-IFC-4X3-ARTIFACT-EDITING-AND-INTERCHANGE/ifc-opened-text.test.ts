import {expect,test} from "bun:test";
import {JSDOM} from "jsdom";
import Ajv from "ajv/dist/2020";
import {resolve} from "node:path";
import cases from "./ifc-opened-text-cases.json";
import schema from "./ifc-opened-text.schema.json";
(await import("./ifc-opened-text-shadow.ts")).register();
const {detailsControlId,detailsControlSelector}=await import(resolve("✏️s/🔌️plugins/🗄️stdio/🧪️tests/🎯️artifact-acceptance/🏃️browser/🎯️details/🟦️.ts"));
const {openedUiOwnerV1}=await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🧩️opened/🔒️adapter/🟦️.ts"));

test("bounded text interaction neutral cases against JSDOM",async()=>{
 expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
 for(const row of cases){
  const dom=new JSDOM('< !doctype html><main role="tree"></main>'.replace("< !", "<!")),doc=dom.window.document;
  try {
   Object.assign(globalThis,{HTMLInputElement:dom.window.HTMLInputElement,HTMLTextAreaElement:dom.window.HTMLTextAreaElement});
   const node=doc.createElement(row.tag) as HTMLInputElement|HTMLTextAreaElement;
   if(node instanceof dom.window.HTMLInputElement)node.type=row.type;
   node.id="field";node.setAttribute("data-ui-node-key",detailsControlId("/entities/15/args/2/value","text"));node.value="initialRepeat" in row?"x".repeat(row.initialRepeat!):"Before";
   if("disabled" in row)node.disabled=true;if("readonly" in row)node.readOnly=true;
   doc.querySelector("main")!.append(node);if("multiple" in row)doc.querySelector("main")!.append(node.cloneNode());
   const before=node.value;let inputs=0;node.addEventListener("input",()=>inputs++);
   const locator=(selector:string)=>({
    first(){return this;},async waitFor(){if(!doc.querySelector(selector))throw Error("missing");},async count(){return doc.querySelectorAll(selector).length;},
    async evaluate(fn:(node:Element,arg:any)=>any,arg:any){return fn(doc.querySelector(selector)!,arg);},
    async fill(value:string){if(node.matches(":disabled")||node.readOnly)throw Error("not editable");node.value=value;node.dispatchEvent(new dom.window.Event("input",{bubbles:true}));}
   });
   const selector=detailsControlSelector("/entities/15/args/2/value","text");const controller=new AbortController(),owner=openedUiOwnerV1({locator,close:async()=>{}} as never,controller.signal),value="repeat" in row?"x".repeat(row.repeat!):row.value!;
   if(row.result==="ok"){await owner.ui.fillText(selector,value);expect(await owner.ui.readValue(selector)).toBe(value);expect(inputs).toBe(1);}
   else if(row.result==="reject"){await expect(owner.ui.fillText(selector,value)).rejects.toThrow();expect(node.value).toBe(before);expect(inputs).toBe(0);}
   else await expect(owner.ui.readValue(selector)).rejects.toThrow();
   await owner.finish();expect(()=>owner.ui.readValue(selector)).toThrow();
  } finally {dom.window.close();}
 }
});

test("cancelled session refuses before interacting",async()=>{
 const controller=new AbortController();controller.abort(Error("cancelled"));let touched=false;
 const owner=openedUiOwnerV1({locator:()=>{touched=true;throw Error("unexpected");},close:async()=>{}} as never,controller.signal);
 expect(()=>owner.ui.fillText("#field","draft")).toThrow("cancelled");expect(touched).toBe(false);await owner.finish();
});
