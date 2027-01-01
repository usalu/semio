/** 🧪 An earlier-IFC quantity draft carries its original unit and requires fresh edit proof. */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {JSDOM} from "jsdom";
import {createEarlierPropertyPanel,type EarlierPropertyRow,type EarlierPropertyPort} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/earlier-property-panel.ts";
import cases from "./ifc-scalar-draft.json";
import schema from "./ifc-scalar-draft.schema.json";

const html=await Bun.file(new URL("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/index.html",import.meta.url)).text();
const wait=async(predicate:()=>boolean)=>{
 const deadline=Date.now()+1500;
 while(!predicate()){
  if(Date.now()>deadline)throw Error("Property panel did not settle");
  await new Promise(resolve=>setTimeout(resolve,5));
 }
};
const address={product:44n,relation:50n,set:49n,property:47n};
const row=(value:string,scale10:number):EarlierPropertyRow=>({
 ownership:{kind:"occurrence",relation:address.relation},
 set:address.set,property:address.property,setName:"BaseQuantities",name:"Length",editable:false,
 value:{kind:"quantity",type:"IFCQUANTITYLENGTH",value:value+"e0",unit:{kind:"resolved",id:38n,via:"project",dimension:"length",scale10}},
});

test("scalar draft cases match the neutral contract",()=>{
 expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
});

for(const entry of cases)test(entry.name,async()=>{
 const dom=new JSDOM(html),doc=dom.window.document;
 const byId=<T extends HTMLElement>(id:string)=>doc.getElementById(id) as T;
 let revision="r1",reported=row("450",0),proofValue="45.E1",checks=0;
 const edits:Array<{revision:string;value:unknown}>=[];
 const declined=async()=>{throw Error("Unexpected property operation");};
 const port:EarlierPropertyPort={
  canEditReportedQuantity:true,canEditTypeLabel:false,canForkIdentifier:false,
  readProperties:async(product,requestId)=>({kind:"properties",revision,requestId,product,rows:[reported],truncated:false}),
  checkPrivateScalar:async(pinned,tuple,requestId)=>{
   expect(pinned).toBe(revision);
   expect(tuple).toEqual(address);
   checks++;
   return {kind:"property-scalar-eligibility",revision:pinned,requestId,...tuple,value:{kind:"quantity-length",value:proofValue},eligible:true};
  },
  editPrivateScalarAtRevision:async(pinned,edit)=>{
   edits.push({revision:pinned,value:edit.value});
   return {kind:"property-scalar",id:edit.property,slot:3,...address,value:edit.value};
  },
  checkPrivateLabel:declined,editPropertyAtRevision:declined,checkPrivateTypeLabel:declined,editTypeLabelAtRevision:declined,forkIdentifierAtRevision:declined,
 };
 const panel=createEarlierPropertyPanel(doc,()=>port,()=>{},64,true,()=>{},()=>{});
 try{
  panel.update({model:{},session:{},selection:{},product:address.product},"de",false);
  panel.inspect();
  const check=byId<HTMLButtonElement>("earlier-property-check");
  await wait(()=>!check.hidden);
  check.click();
  const apply=byId<HTMLButtonElement>("property-apply"),field=byId<HTMLInputElement>("property-number");
  await wait(()=>!apply.disabled);
  field.value="600,5";
  field.dispatchEvent(new dom.window.Event("input",{bubbles:true}));
  expect(panel.hasDraft()).toBe(true);
  revision="r2";reported=row(entry.value,entry.unitExponent);proofValue=entry.value.slice(0,-1)+".E1";
  panel.markStale();
  const recheck=byId<HTMLButtonElement>("earlier-property-revalidate");
  expect(recheck.hidden).toBe(false);
  expect(apply.disabled).toBe(true);
  recheck.focus();
  recheck.click();
  await wait(()=>!recheck.disabled||recheck.hidden);
  expect(field.value).toBe("600,5");
  expect(apply.disabled).toBe(!entry.rechecked);
  if(entry.rechecked){
   expect(checks).toBe(2);
   expect(doc.activeElement).toBe(field);
   apply.click();
   await wait(()=>edits.length===1);
   expect(edits[0]).toEqual({revision:"r2",value:{kind:"quantity-length",value:"6005.E-1"}});
  }else{
   expect(checks).toBe(1);
   expect(edits).toEqual([]);
  }
 }finally{panel.dispose();dom.window.close();}
});
