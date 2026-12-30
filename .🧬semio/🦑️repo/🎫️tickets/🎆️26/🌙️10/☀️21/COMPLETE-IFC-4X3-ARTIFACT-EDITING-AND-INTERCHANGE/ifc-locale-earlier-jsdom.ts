import assert from "node:assert/strict";
import {JSDOM} from "jsdom";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
const proto=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
if(process.env.IFC_LOCALE_DRAFT_OVERLAY==="1")(await import("./ifc-locale-draft-overlay.ts")).register();
const {createEarlierPropertyPanel}=await import(resolve(proto,"earlier-property-panel.ts")),dom=new JSDOM(await readFile(resolve(proto,"index.html"),"utf8")),doc=dom.window.document,turn=()=>new Promise<void>(r=>setTimeout(r,0));
try{
 const rows=[{ownership:{kind:"occurrence" as const,relation:3n},set:2n,property:1n,setName:"P",name:"row",value:{kind:"label" as const,value:"before"},editable:false}];
 const port={readProperties(product:bigint,requestId:string){return Promise.resolve({kind:"properties" as const,requestId,revision:"r",product,rows,truncated:false});}};
 const panel=createEarlierPropertyPanel(doc,()=>port as any,()=>{},4096,true,()=>{},()=>{}),owner={model:{},session:{},selection:{},product:30n};panel.update(owner,"en",false);panel.inspect();await turn();await turn();
 const selector=doc.getElementById("property-selector") as HTMLSelectElement,value=doc.getElementById("property-value") as HTMLTextAreaElement,option=selector.selectedOptions[0]!,label=option.textContent;value.value="unsaved";value.dispatchEvent(new dom.window.Event("input",{bubbles:true}));
 panel.update(owner,"de",false);assert.equal(value.value,"unsaved");assert.equal(panel.hasDraft(),true);assert.equal(selector.selectedOptions[0],option);assert.notEqual(option.textContent,label);panel.update(owner,"en",false);assert.equal(value.value,"unsaved");assert.equal(selector.selectedOptions[0],option);panel.dispose();console.log(JSON.stringify({draft:true,optionIdentity:true,relocalized:true}));
}finally{dom.window.close();}
