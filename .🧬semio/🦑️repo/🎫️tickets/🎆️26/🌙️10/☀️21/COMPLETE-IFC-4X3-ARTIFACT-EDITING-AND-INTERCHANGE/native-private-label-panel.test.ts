/** 🧪 Virtual panel with actual EditionSession and isolated IFC2X3 worker. */
import {afterAll,expect,test} from "bun:test";
import {JSDOM} from "jsdom";
import {resolve} from "node:path";
import {registerLabelSessionV1} from "./native-private-label-session-overlay";
import {registerLabelPanelV1} from "./native-private-label-panel-overlay";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype"),fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📐️geometry/official-architecture.ifc"),g=globalThis as any,realWorker=g.Worker,oldDocument=g.document,workers:any[]=[];
class IsolatedWorker {constructor(){const worker=new realWorker(new URL("./native-private-label-thread-entry.ts",import.meta.url),{type:"module"});workers.push(worker);return worker}}
g.Worker=IsolatedWorker;registerLabelSessionV1();registerLabelPanelV1();
const {EditionSession}=await import(root+"/edition.ts"),{createEarlierPropertyPanel}=await import(root+"/earlier-property-panel.ts");
afterAll(()=>{for(const w of workers)w.terminate();g.Worker=realWorker;g.document=oldDocument});
const control=()=>({signal:AbortSignal.timeout(8000)});
async function until(test:()=>boolean){const end=Date.now()+8000;while(!test()){if(Date.now()>end)throw Error("panel timeout");await new Promise(r=>setTimeout(r,10))}}
async function setup(language:"en"|"de"="en",withHeld=true,refuseCapture=false){
 const source=await Bun.file(fixture).text(),html=await Bun.file(root+"/index.html").text(),dom=new JSDOM(html),doc=dom.window.document;doc.documentElement.dataset.ifcWorkerVersion="0123456789abcdef";g.document=doc;
 const session=new EditionSession("IFC2X3",new Blob([source]));await session.open(control());
 const port:any={canEditReportedQuantity:false,canEditTypeLabel:false,canForkIdentifier:false,readProperties:(...args:any[])=>(session.readProperties as any)(...args),checkPrivateLabel:(...args:any[])=>(session.checkPrivateLabel as any)(...args),editPropertyAtRevision:(...args:any[])=>(session.editPropertyAtRevision as any)(...args),
  heldLabel:{capture:(revision:string,tuple:any,c:any)=>(session as any).holdPrivateLabelDraftV1(revision,tuple,c),recheck:(handle:object,c:any)=>(session as any).recheckPrivateLabelDraftV1(handle,session.revision,c),apply:(handle:object,revision:string,_tuple:any,value:string,c:any)=>(session as any).applyPrivateLabelDraftV1(handle,revision,value,c),discard:(handle:object)=>(session as any).discardPrivateLabelDraftV1(handle,control())}};
 if(!withHeld)delete port.heldLabel;else if(refuseCapture)port.heldLabel.capture=()=>Promise.reject(Error("unsupported"));
 const commits:any[]=[],panel=createEarlierPropertyPanel(doc,()=>port,(x:any)=>commits.push(x),4096,true,({commit}:any)=>commit(),()=>{}),owner={model:{},session,selection:{},product:44n};
 panel.update(owner,language,false);panel.inspect();const select=doc.getElementById("property-selector") as HTMLSelectElement,field=doc.getElementById("property-value") as HTMLTextAreaElement,apply=doc.getElementById("property-apply") as HTMLButtonElement;
 await until(()=>!!select.querySelector('option[value="o:50:49:47"]'));select.value="o:50:49:47";select.dispatchEvent(new dom.window.Event("change",{bubbles:true}));
 (doc.getElementById("earlier-property-check") as HTMLButtonElement).click();await until(()=>!apply.disabled);
 field.value="Pending draft";field.dispatchEvent(new dom.window.Event("input",{bubbles:true}));
 return {source,dom,doc,session,panel,select,field,apply,commits,port,cleanup(){panel.dispose();session.close();dom.window.close()}};
}
test("a real unrelated material edit preserves the draft and owner-rechecked apply",async()=>{
 const x=await setup();
 try{
  await x.session.editPrivateMaterialAtRevision(x.session.revision!,{kind:"setPrivateMaterial",product:44n,relation:51n,material:52n,value:"Changed concrete"},control());x.panel.markStale();
  expect(x.field.value).toBe("Pending draft");expect(x.field.readOnly).toBe(true);expect(x.apply.disabled).toBe(true);
  const retry=x.doc.getElementById("earlier-property-revalidate") as HTMLButtonElement;expect(retry.hidden).toBe(false);retry.focus();retry.click();await until(()=>!x.apply.disabled);expect(x.doc.activeElement).toBe(x.field);
  expect(x.field.value).toBe("Pending draft");(x.doc.getElementById("property-form") as HTMLFormElement).dispatchEvent(new x.dom.window.Event("submit",{bubbles:true,cancelable:true}));
  await until(()=>x.commits.length===1);expect(x.session.draftCommands()).toHaveLength(2);
  const output=await x.session.save(control());expect(await output.text()).toBe(x.source.replace("#52=IFCMATERIAL('concrete_reinforced_in-situ');","#52=IFCMATERIAL('Changed concrete');").replace("IFCLABEL('REI30')","IFCLABEL('Pending draft')"));
 }finally{x.cleanup()}
},30000);
test("a changed target retains the German draft and refuses apply",async()=>{
 const x=await setup("de");
 try{
  await x.session.editPropertyAtRevision(x.session.revision!,{kind:"setPrivateLabel",product:44n,relation:50n,set:49n,property:47n,value:"Other"},control());x.panel.markStale();
  const retry=x.doc.getElementById("earlier-property-revalidate") as HTMLButtonElement;expect(retry.textContent).toContain("Entwurf");retry.click();
  await until(()=>retry.disabled===false);expect(x.field.value).toBe("Pending draft");expect(x.field.readOnly).toBe(true);expect(x.apply.disabled).toBe(true);expect(x.commits).toHaveLength(0);
 }finally{x.cleanup()}
},30000);

test("a later revision rejects the stale apply and keeps the draft recheckable",async()=>{
 const x=await setup();
 try{
  await x.session.editPrivateMaterialAtRevision(x.session.revision!,{kind:"setPrivateMaterial",product:44n,relation:51n,material:52n,value:"Changed concrete"},control());x.panel.markStale();
  const retry=x.doc.getElementById("earlier-property-revalidate") as HTMLButtonElement;retry.click();await until(()=>!x.apply.disabled);
  await x.session.edit({kind:"setDescription",id:44n,value:"Later"},control());
  (x.doc.getElementById("property-form") as HTMLFormElement).dispatchEvent(new x.dom.window.Event("submit",{bubbles:true,cancelable:true}));
  await until(()=>!retry.hidden&&!retry.disabled);expect(x.apply.disabled).toBe(true);expect(x.field.value).toBe("Pending draft");expect(x.field.readOnly).toBe(true);
  retry.click();await until(()=>!x.apply.disabled);expect(x.field.value).toBe("Pending draft");
 }finally{x.cleanup()}
},30000);
test("without IFC2X3 held capability the existing stale path remains read-only",async()=>{
 const x=await setup("en",false);
 try{
  await x.session.editPrivateMaterialAtRevision(x.session.revision!,{kind:"setPrivateMaterial",product:44n,relation:51n,material:52n,value:"Changed concrete"},control());x.panel.markStale();
  expect((x.doc.getElementById("earlier-property-revalidate") as HTMLButtonElement).hidden).toBe(true);expect(x.field.value).toBe("Pending draft");expect(x.apply.disabled).toBe(true);
 }finally{x.cleanup()}
},30000);
test("cancelling a pending recheck preserves the stale draft",async()=>{
 const x=await setup();
 try{
  await x.session.editPrivateMaterialAtRevision(x.session.revision!,{kind:"setPrivateMaterial",product:44n,relation:51n,material:52n,value:"Changed concrete"},control());x.panel.markStale();
  x.port.heldLabel.recheck=()=>new Promise(()=>{});
  const retry=x.doc.getElementById("earlier-property-revalidate") as HTMLButtonElement,cancel=x.doc.getElementById("earlier-property-cancel") as HTMLButtonElement;retry.click();await until(()=>!cancel.hidden);cancel.click();
  expect(x.field.value).toBe("Pending draft");expect(x.field.readOnly).toBe(true);expect(x.apply.disabled).toBe(true);expect(retry.hidden).toBe(false);
 }finally{x.cleanup()}
},30000);

test("an unsupported baseline leaves the original edit path available",async()=>{
 const x=await setup("en",true,true);
 try{expect(x.apply.disabled).toBe(false);await x.session.editPrivateMaterialAtRevision(x.session.revision!,{kind:"setPrivateMaterial",product:44n,relation:51n,material:52n,value:"Changed concrete"},control());x.panel.markStale();expect((x.doc.getElementById("earlier-property-revalidate") as HTMLButtonElement).hidden).toBe(true);expect(x.field.value).toBe("Pending draft");expect(x.apply.disabled).toBe(true)}finally{x.cleanup()}
},30000);

test("ordinary pre-stale apply retains its existing edit path and releases the hold",async()=>{
 const x=await setup();
 try{
  let discarded=0;const discard=x.port.heldLabel.discard;x.port.heldLabel.discard=(handle:object)=>{discarded++;return discard(handle)};
  (x.doc.getElementById("property-form") as HTMLFormElement).dispatchEvent(new x.dom.window.Event("submit",{bubbles:true,cancelable:true}));
  await until(()=>x.commits.length===1);await until(()=>discarded===1);
  expect(x.session.draftCommands()).toHaveLength(1);expect((x.session.draftCommands()[0] as any).kind).toBe("setPrivateLabel");
 }finally{x.cleanup()}
},30000);
test("explicit inspection discard releases the retained owner handle",async()=>{
 const x=await setup();
 try{
  let discarded=0;const discard=x.port.heldLabel.discard;x.port.heldLabel.discard=(handle:object)=>{discarded++;return discard(handle)};
  await x.session.editPrivateMaterialAtRevision(x.session.revision!,{kind:"setPrivateMaterial",product:44n,relation:51n,material:52n,value:"Changed concrete"},control());x.panel.markStale();
  (x.doc.getElementById("inspect-properties") as HTMLButtonElement).click();await until(()=>discarded===1);await until(()=>x.field.value!=="Pending draft");
  expect(x.field.value).not.toBe("Pending draft");
 }finally{x.cleanup()}
},30000);

test("owner removal hides the retained-draft action",async()=>{
 const x=await setup();
 try{x.panel.markStale();const retry=x.doc.getElementById("earlier-property-revalidate") as HTMLButtonElement;expect(retry.hidden).toBe(false);x.panel.update(undefined,"en",false);expect(retry.hidden).toBe(true)}finally{x.cleanup()}
},30000);
