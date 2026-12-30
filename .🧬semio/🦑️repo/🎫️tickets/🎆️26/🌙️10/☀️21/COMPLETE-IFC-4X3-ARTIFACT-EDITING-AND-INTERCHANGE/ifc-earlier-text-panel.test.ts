import {expect,test} from "bun:test";
import {JSDOM} from "jsdom";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
(await import("./ifc-earlier-text-shadow.ts")).register();
const base=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const {createEarlierPropertyPanel}=await import(resolve(base,"earlier-property-panel.ts"));
const turn=()=>new Promise<void>(r=>setTimeout(r,0));
for(const locale of ["en","de"] as const)test(`text panel ${locale}: proof and multiline edit`,async()=>{
 const dom=new JSDOM(await readFile(resolve(base,"index.html"),"utf8")),doc=dom.window.document;
 try{const address={product:30n,set:2n,relation:3n,property:1n},edits:any[]=[];const row={ownership:{kind:"occurrence",relation:3n},set:2n,property:1n,setName:"P",name:"Value",value:{kind:"scalar",type:"IFCTEXT",value:"Before"},editable:false};
 const port={readProperties(product:bigint,requestId:string){return Promise.resolve({kind:"properties",requestId,revision:"r",product,rows:[row],truncated:false});},checkPrivateScalar(revision:string,tuple:any,requestId:string,type:string){expect(type).toBe("IFCTEXT");return Promise.resolve({kind:"property-scalar-eligibility",revision,requestId,...tuple,value:{kind:"text",value:"Before"},eligible:true});},editPrivateScalarAtRevision(revision:string,edit:any){edits.push({revision,edit});return Promise.resolve({kind:"property-scalar",id:1n,...address,slot:2,value:edit.value});}};
 const panel=createEarlierPropertyPanel(doc,()=>port,()=>{},4096);panel.update({model:{},session:{},selection:{},product:30n},locale,false);panel.inspect();await turn();const apply=doc.getElementById("property-apply") as HTMLButtonElement;expect(apply.disabled).toBe(true);(doc.getElementById("earlier-property-check") as HTMLButtonElement).click();await turn();expect(apply.disabled).toBe(false);const field=doc.getElementById("property-value") as HTMLTextAreaElement;expect(field.hidden).toBe(false);field.value="Line 1\nO'Brien 😃";field.dispatchEvent(new dom.window.Event("input",{bubbles:true}));(doc.getElementById("property-form") as HTMLFormElement).dispatchEvent(new dom.window.Event("submit",{bubbles:true,cancelable:true}));await turn();expect(edits).toEqual([{revision:"r",edit:{kind:"setPrivateScalar",...address,value:{kind:"text",value:"Line 1\nO'Brien 😃"}}}]);panel.dispose();}finally{dom.window.close();}
});
