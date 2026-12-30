import {expect,test} from "bun:test";
import {JSDOM} from "jsdom";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
const panelPath=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/earlier-property-panel.ts");
if(!process.env.IFC_SCALAR_BASELINE)(await import("./ifc-earlier-scalar-panel-shadow.ts")).register();
const {createEarlierPropertyPanel}=await import(panelPath);
const html=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/index.html");
const turn=()=>new Promise<void>(resolve=>setTimeout(resolve,0));
const address={product:30n,set:2n,relation:3n,property:1n};
for(const example of [{type:"IFCBOOLEAN",initial:"T",typed:{kind:"boolean",value:true},draft:"F",expected:{kind:"boolean",value:false},field:"property-boolean"},{type:"IFCINTEGER",initial:"7",typed:{kind:"integer",value:"7"},draft:"-9223372036854775808",expected:{kind:"integer",value:"-9223372036854775808"},field:"property-number"}])test(example.type+" preflight and typed edit",async()=>{
 const dom=new JSDOM(await readFile(html,"utf8")),doc=dom.window.document;
 try{
  const calls:any[]=[],edits:any[]=[];const row={ownership:{kind:"occurrence",relation:3n},set:2n,property:1n,setName:"Pset",name:"Value",value:{kind:"scalar",type:example.type,value:example.initial},editable:false};
  const port={readProperties(product:bigint,requestId:string){return Promise.resolve({kind:"properties",requestId,revision:"r1",product,rows:[row],truncated:false});},
   checkPrivateScalar(revision:string,tuple:any,requestId:string,type:string){calls.push({revision,tuple,requestId,type});return Promise.resolve({kind:"property-scalar-eligibility",revision,requestId,...tuple,value:example.typed,eligible:true});},
   editPrivateScalarAtRevision(revision:string,edit:any){edits.push({revision,edit});return Promise.resolve({kind:"property-scalar",id:1n,...address,slot:2,value:edit.value});}};
  const panel=createEarlierPropertyPanel(doc,()=>port,()=>{},4096),owner={model:{},session:{},selection:{},product:30n};panel.update(owner,"en",false);panel.inspect();await turn();
  const apply=doc.getElementById("property-apply") as HTMLButtonElement,check=doc.getElementById("earlier-property-check") as HTMLButtonElement;expect(apply.disabled).toBe(true);expect(check.hidden).toBe(false);check.click();await turn();
  expect(calls[0].tuple).toEqual(address);expect(calls[0].type).toBe(example.type);expect(apply.disabled).toBe(false);
  const control=doc.getElementById(example.field) as HTMLInputElement|HTMLSelectElement;control.value=example.draft;control.dispatchEvent(new dom.window.Event(example.type==="IFCBOOLEAN"?"change":"input",{bubbles:true}));
  (doc.getElementById("property-form") as HTMLFormElement).dispatchEvent(new dom.window.Event("submit",{bubbles:true,cancelable:true}));await turn();
  expect(edits[0]).toEqual({revision:"r1",edit:{kind:"setPrivateScalar",...address,value:example.expected}});panel.dispose();
 }finally{dom.window.close();}
});
test("invalid integer is localized without sending an edit",async()=>{
 const dom=new JSDOM(await readFile(html,"utf8")),doc=dom.window.document;
 try{let edits=0;const row={ownership:{kind:"occurrence",relation:3n},set:2n,property:1n,setName:"P",name:"Value",value:{kind:"scalar",type:"IFCINTEGER",value:"7"},editable:false};
 const port={readProperties(product:bigint,requestId:string){return Promise.resolve({kind:"properties",requestId,revision:"r",product,rows:[row],truncated:false});},checkPrivateScalar(revision:string,tuple:any,requestId:string){return Promise.resolve({kind:"property-scalar-eligibility",revision,requestId,...tuple,value:{kind:"integer",value:"7"},eligible:true});},editPrivateScalarAtRevision(){edits++;throw Error("unexpected");}};
 const panel=createEarlierPropertyPanel(doc,()=>port,()=>{},4096),owner={model:{},session:{},selection:{},product:30n};panel.update(owner,"de",false);panel.inspect();await turn();(doc.getElementById("earlier-property-check") as HTMLButtonElement).click();await turn();
 const number=doc.getElementById("property-number") as HTMLInputElement;number.value="9223372036854775808";number.dispatchEvent(new dom.window.Event("input",{bubbles:true}));(doc.getElementById("property-form") as HTMLFormElement).dispatchEvent(new dom.window.Event("submit",{bubbles:true,cancelable:true}));await turn();
 expect(edits).toBe(0);expect(number.value).toBe("9223372036854775808");expect(doc.getElementById("property-status")!.textContent).toContain("ungültig");panel.dispose();
 }finally{dom.window.close();}
});

test("existing label preflight and edit remain unchanged",async()=>{
 const dom=new JSDOM(await readFile(html,"utf8")),doc=dom.window.document;
 try{const calls:any[]=[];const row={ownership:{kind:"occurrence",relation:3n},set:2n,property:1n,setName:"P",name:"Label",value:{kind:"label",value:"old"},editable:false};
 const port={readProperties(product:bigint,requestId:string){return Promise.resolve({kind:"properties",requestId,revision:"r",product,rows:[row],truncated:false});},checkPrivateLabel(revision:string,tuple:any,requestId:string){return Promise.resolve({kind:"property-eligibility",revision,requestId,...tuple,value:"old",eligible:true});},editPropertyAtRevision(revision:string,edit:any){calls.push({revision,edit});return Promise.resolve({kind:"property",id:1n,...address,slot:2,value:edit.value});}};
 const panel=createEarlierPropertyPanel(doc,()=>port,()=>{},4096),owner={model:{},session:{},selection:{},product:30n};panel.update(owner,"en",false);panel.inspect();await turn();(doc.getElementById("earlier-property-check") as HTMLButtonElement).click();await turn();
 const value=doc.getElementById("property-value") as HTMLTextAreaElement;value.value="new";value.dispatchEvent(new dom.window.Event("input",{bubbles:true}));(doc.getElementById("property-form") as HTMLFormElement).dispatchEvent(new dom.window.Event("submit",{bubbles:true,cancelable:true}));await turn();
 expect(calls).toEqual([{revision:"r",edit:{kind:"setPrivateLabel",...address,value:"new"}}]);panel.dispose();
 }finally{dom.window.close();}
});

test("wrong typed proof and a late selection proof never enable editing",async()=>{
 const dom=new JSDOM(await readFile(html,"utf8")),doc=dom.window.document;
 try{const checks:any[]=[],row={ownership:{kind:"occurrence",relation:3n},set:2n,property:1n,setName:"P",name:"Value",value:{kind:"scalar",type:"IFCINTEGER",value:"7"},editable:false};
 const port={readProperties(product:bigint,requestId:string){return Promise.resolve({kind:"properties",requestId,revision:"r",product,rows:[row],truncated:false});},checkPrivateScalar(revision:string,tuple:any,requestId:string){let done!:(x:any)=>void;const promise=new Promise(resolve=>done=resolve);checks.push({revision,tuple,requestId,done});return promise;},editPrivateScalarAtRevision(){throw Error("unexpected");}};
 const panel=createEarlierPropertyPanel(doc,()=>port,()=>{},4096),a={model:{},session:{},selection:{},product:30n};panel.update(a,"en",false);panel.inspect();await turn();(doc.getElementById("earlier-property-check") as HTMLButtonElement).click();await turn();
 checks[0].done({kind:"property-scalar-eligibility",revision:"r",requestId:checks[0].requestId,...address,value:{kind:"boolean",value:true},eligible:true});await turn();expect((doc.getElementById("property-apply") as HTMLButtonElement).disabled).toBe(true);
 (doc.getElementById("earlier-property-check") as HTMLButtonElement).click();await turn();panel.update({...a,selection:{},product:31n},"en",false);checks[1].done({kind:"property-scalar-eligibility",revision:"r",requestId:checks[1].requestId,...address,value:{kind:"integer",value:"7"},eligible:true});await turn();expect((doc.getElementById("property-apply") as HTMLButtonElement).disabled).toBe(true);panel.dispose();
 }finally{dom.window.close();}
});
