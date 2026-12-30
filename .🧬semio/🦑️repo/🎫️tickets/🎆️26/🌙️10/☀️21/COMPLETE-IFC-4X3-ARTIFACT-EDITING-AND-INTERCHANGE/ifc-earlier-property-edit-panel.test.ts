import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {JSDOM} from "jsdom";
if(!process.env.IFC_PROPERTY_BASELINE)(await import("./ifc-earlier-property-edit-panel-shadow.ts")).register();
const {createEarlierPropertyPanel}=await import("./ifc-earlier-property-panel.ts");
const html=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/index.html");
const turn=()=>new Promise<void>(resolve=>setTimeout(resolve,0));
function deferred(){let resolve!:(x:any)=>void,reject!:(x:any)=>void;const promise=new Promise<any>((a,b)=>{resolve=a;reject=b;});return {promise,resolve,reject};}
const row={ownership:{kind:"occurrence",relation:3n},set:2n,property:1n,setName:"Pset",name:"Reference",value:{kind:"label",value:"old"},editable:false};
const input={product:30n,set:2n,relation:3n,property:1n};
test("preflight binds exact tuple and selected generation before enabling apply",async()=>{
 const dom=new JSDOM(await readFile(html,"utf8")),doc=dom.window.document;
 try{
  const checks:any[]=[],edits:any[]=[];const port={readProperties(product:bigint,requestId:string){return Promise.resolve({kind:"properties",requestId,revision:"r1",product,rows:[row],truncated:false});},
   checkPrivateLabel(revision:string,tuple:any,requestId:string,control:any){const d=deferred();checks.push({revision,tuple,requestId,control,...d});return d.promise;},
   editPropertyAtRevision(revision:string,edit:any){edits.push({revision,edit});return Promise.resolve({kind:"property",id:1n,...input,slot:2,value:edit.value});}};
  const panel=createEarlierPropertyPanel(doc,()=>port,()=>{},4096),a={model:{},session:{},selection:{},product:30n};panel.update(a,"en",false);panel.inspect();await turn();
  const apply=doc.getElementById("property-apply") as HTMLButtonElement,check=doc.getElementById("earlier-property-check") as HTMLButtonElement;
  expect(apply.disabled).toBe(true);expect(check).not.toBeNull();check.click();await turn();expect(checks[0].revision).toBe("r1");expect(checks[0].tuple).toEqual(input);
  const proof=(c:any)=>({kind:"property-eligibility",revision:c.revision,requestId:c.requestId,...input,value:"old",eligible:true});
  panel.update({...a,selection:{},product:31n},"en",false);checks[0].resolve(proof(checks[0]));await turn();expect(apply.disabled).toBe(true);
  panel.update({...a,selection:{}},"en",false);panel.inspect();await turn();check.click();await turn();checks[1].resolve(proof(checks[1]));await turn();expect(apply.disabled).toBe(false);
  const value=doc.getElementById("property-value") as HTMLTextAreaElement;value.value="new";value.dispatchEvent(new dom.window.Event("input",{bubbles:true}));
  (doc.getElementById("property-form") as HTMLFormElement).dispatchEvent(new dom.window.Event("submit",{bubbles:true,cancelable:true}));await turn();
  expect(edits[0].revision).toBe("r1");expect(edits[0].edit).toEqual({kind:"setPrivateLabel",...input,value:"new"});panel.dispose();
 }finally{dom.window.close();}
});
test("capacity refusal remains localized and disabled",async()=>{
 const dom=new JSDOM(await readFile(html,"utf8")),doc=dom.window.document;
 try{const port={readProperties(product:bigint,requestId:string){return Promise.resolve({kind:"properties",requestId,revision:"r1",product,rows:[row],truncated:false});},
 checkPrivateLabel(){return Promise.reject(Error("ifc.label.capacity"));},editPropertyAtRevision(){throw Error("unexpected");}};
 const panel=createEarlierPropertyPanel(doc,()=>port,()=>{},4096),owner={model:{},session:{},selection:{},product:30n};
 panel.update(owner,"en",false);panel.inspect();await turn();(doc.getElementById("earlier-property-check") as HTMLButtonElement).click();await turn();
 expect(doc.getElementById("property-status")!.textContent).toContain("limit");expect((doc.getElementById("property-apply") as HTMLButtonElement).disabled).toBe(true);
 panel.update(owner,"de",false);expect(doc.getElementById("property-status")!.textContent).toContain("Grenze");panel.dispose();
 }finally{dom.window.close();}
});

test("stale commit revokes eligibility and retains the draft",async()=>{
 const dom=new JSDOM(await readFile(html,"utf8")),doc=dom.window.document;
 try{const port={readProperties(product:bigint,requestId:string){return Promise.resolve({kind:"properties",requestId,revision:"r1",product,rows:[row],truncated:false});},
 checkPrivateLabel(revision:string,tuple:any,requestId:string){return Promise.resolve({kind:"property-eligibility",revision,requestId,...tuple,value:"old",eligible:true});},
 editPropertyAtRevision(){return Promise.reject(Error("ifc.label.stale"));}};
 const panel=createEarlierPropertyPanel(doc,()=>port,()=>{},4096),owner={model:{},session:{},selection:{},product:30n};
 panel.update(owner,"en",false);panel.inspect();await turn();(doc.getElementById("earlier-property-check") as HTMLButtonElement).click();await turn();
 const value=doc.getElementById("property-value") as HTMLTextAreaElement;value.value="unsaved draft";value.dispatchEvent(new dom.window.Event("input",{bubbles:true}));
 (doc.getElementById("property-form") as HTMLFormElement).dispatchEvent(new dom.window.Event("submit",{bubbles:true,cancelable:true}));await turn();
 expect((doc.getElementById("property-apply") as HTMLButtonElement).disabled).toBe(true);expect(value.value).toBe("unsaved draft");expect(doc.getElementById("property-status")!.textContent).toContain("changed");panel.dispose();
 }finally{dom.window.close();}
});

test("shared property preflight gives a localized non-editable explanation",async()=>{
 const dom=new JSDOM(await readFile(html,"utf8")),doc=dom.window.document;
 try{const port={readProperties(product:bigint,requestId:string){return Promise.resolve({kind:"properties",requestId,revision:"r1",product,rows:[row],truncated:false});},
 checkPrivateLabel(){return Promise.reject(Error("ifc.label.shared"));},editPropertyAtRevision(){throw Error("unexpected");}};
 const panel=createEarlierPropertyPanel(doc,()=>port,()=>{},4096),owner={model:{},session:{},selection:{},product:30n};
 panel.update(owner,"en",false);panel.inspect();await turn();(doc.getElementById("earlier-property-check") as HTMLButtonElement).click();await turn();
 expect(doc.getElementById("property-status")!.textContent).toContain("cannot be edited");
 panel.update(owner,"de",false);expect(doc.getElementById("property-status")!.textContent).toContain("nicht bearbeitet");panel.dispose();
 }finally{dom.window.close();}
});
