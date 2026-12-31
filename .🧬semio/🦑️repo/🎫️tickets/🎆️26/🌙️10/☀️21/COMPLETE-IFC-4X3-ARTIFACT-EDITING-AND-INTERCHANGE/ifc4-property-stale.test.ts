/** 📌 Checks stale draft custody and explicit refresh in a real DOM implementation. */
import {expect, test} from "bun:test";
import {resolve} from "node:path";
import Ajv from "ajv";
import {JSDOM} from "jsdom";
import cases from "./IFC4-PROPERTY-STALE-CASES.json";
import schema from "./IFC4-PROPERTY-STALE-CASES.schema.json";

const base=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const {createEarlierPropertyPanel}=await import(resolve(base,"earlier-property-panel.ts"));
const html=await Bun.file(resolve(base,"index.html")).text();
const settle=async()=>{await Bun.sleep(0);};

test("a stale property draft is kept read-only and needs explicit refresh",async()=>{
  expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
  for(const entry of cases){
    const dom=new JSDOM(html),doc=dom.window.document;
    try{
      const data={kind:"label",value:entry.original},row={ownership:{kind:"occurrence",relation:3n},set:2n,property:1n,setName:"Draft",name:"Label",value:data,editable:false};
      let current="first",requests=0,confirm:(()=>void)|undefined;
      const port={
        readProperties:async(product:bigint,requestId:string)=>({kind:"properties",requestId,revision:current,product,rows:[row],truncated:false}),
        checkPrivateLabel:async(revision:string,tuple:Record<string,bigint>,requestId:string)=>{
          requests++;return {kind:"property-eligibility",eligible:true,revision,requestId,value:entry.original,...tuple};
        },
      };
      const panel=createEarlierPropertyPanel(doc,()=>port,()=>{},10,true,intent=>{
        expect(intent.fresh()).toBe(true);
        confirm=intent.commit;
      },()=>{});
      const selection={model:{},session:{},selection:{},product:512n};
      const field=doc.getElementById("property-value") as HTMLTextAreaElement;
      const selector=doc.getElementById("property-selector") as HTMLSelectElement;
      const check=doc.getElementById("earlier-property-check") as HTMLButtonElement;
      const apply=doc.getElementById("property-apply") as HTMLButtonElement;
      panel.update(selection,entry.locale,false);
      panel.inspect();await settle();
      check.click();await settle();
      expect(field.readOnly).toBe(false);
      field.value=entry.draft;field.dispatchEvent(new dom.window.Event("input",{bubbles:true}));
      expect(panel.hasDraft()).toBe(true);
      current="second";
      panel.markStale();
      expect(field.value).toBe(entry.draft);
      expect(field.readOnly).toBe(true);
      expect(selector.disabled).toBe(true);
      expect(check.disabled).toBe(true);
      expect(apply.disabled).toBe(true);
      expect(doc.getElementById("property-status")?.textContent).toBe(entry.stale);
      check.click();await settle();
      expect(requests).toBe(1);
      panel.inspect();await settle();
      expect(confirm).toBeFunction();
      expect(field.value).toBe(entry.draft);
      confirm!();await settle();
      expect(field.value).toBe(entry.original);
      expect(selector.disabled).toBe(false);
      expect(panel.hasDraft()).toBe(false);
      panel.dispose();
    }finally{dom.window.close();}
  }
});
