import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join,resolve } from "node:path";
import Ajv from "ajv/dist/2020";
import { JSDOM } from "jsdom";
import { jsdomAssets } from "./ifc-jsdom-assets.ts";
import cases from "./ifc-replacement-guard-cases.json";
import schema from "./ifc-replacement-guard.schema.json";
import unload from "./ifc-unsaved-unload-cases.json";
import pending from "./ifc-pending-text-field-cases.json";
import pendingSchema from "./ifc-pending-text-field.schema.json";

(await import("./ifc-replacement-r167-overlay.ts")).register();
assert.ok(new Ajv({strict:true}).compile(schema)(cases));
const assets=await jsdomAssets();
const resolveHtml=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/index.html");
const testHtml=(await import("./ifc-replacement-r167-overlay.ts")).updates.get(resolveHtml)!;
const dom=new JSDOM(testHtml,{url:"http://localhost/",pretendToBeVisual:true});
const win=dom.window;
const testUnload=process.env.IFC_TEST_UNLOAD_GUARD==="1";
const unloadListeners=new Set<unknown>();
if(testUnload){
 const add=win.addEventListener.bind(win),remove=win.removeEventListener.bind(win);
 win.addEventListener=(type,listener,options)=>{if(type==="beforeunload")unloadListeners.add(listener);add(type,listener,options);};
 win.removeEventListener=(type,listener,options)=>{if(type==="beforeunload")unloadListeners.delete(listener);remove(type,listener,options);};
}
function unloadState(key:keyof typeof unload.cases){
 if(!testUnload)return;
 const event=new win.Event("beforeunload",{cancelable:true});
 win.dispatchEvent(event);
 assert.deepEqual({listeners:unloadListeners.size,cancelled:event.defaultPrevented},unload.cases[key],key);
}
for(const name of ["window","document","navigator","HTMLElement","HTMLInputElement","HTMLTextAreaElement","HTMLFormElement","HTMLSelectElement","HTMLCanvasElement","HTMLDialogElement","Element","Event","CustomEvent","Option","localStorage"]){
 Object.defineProperty(globalThis,name,{configurable:true,value:(win as any)[name]});
}
class UnavailableWorker {constructor(){throw Error("Worker not available in jsdom");}}
const fixture=await readFile(join(import.meta.dirname,"ifc-wall-opening-authored.ifc"));
Object.assign(globalThis,{devicePixelRatio:1,requestAnimationFrame:()=>1,cancelAnimationFrame:()=>{}});
let sampleReads=0;
Object.defineProperties(globalThis,{
 Worker:{configurable:true,value:UnavailableWorker},
 fetch:{configurable:true,value:async()=>{sampleReads++;return new Response(fixture);}},
});
const fakeDialog=win.HTMLDialogElement.prototype;
if(typeof fakeDialog.showModal!=="function")fakeDialog.showModal=function(){
 this.open=true;
 this.querySelector<HTMLElement>("[autofocus]")?.focus();
};
if(typeof fakeDialog.close!=="function")fakeDialog.close=function(value=""){
 this.returnValue=value;
 this.open=false;
 this.dispatchEvent(new win.Event("close"));
};
const get=<T extends HTMLElement>(id:string)=>{const e=win.document.getElementById(id);assert.ok(e,id);return e as T;};
const expires=Date.now()+12_000;
async function wait(condition:()=>boolean,label:string){
 while(!condition()){
  if(Date.now()>expires)throw Error(label+" "+get("status").textContent);
  await new Promise(resolve=>setTimeout(resolve,5));
 }
}
const change=(select:HTMLSelectElement,value:string)=>{
 select.value=value;
 assert.equal(select.value,value);
 select.dispatchEvent(new win.Event("change",{bubbles:true}));
};
const file=get<HTMLInputElement>("file"),save=get<HTMLButtonElement>("export"),select=get<HTMLSelectElement>("entity");
const apply=get<HTMLButtonElement>("apply"),undo=get<HTMLButtonElement>("undo"),name=get<HTMLInputElement>("name");
const chosen=get<HTMLSelectElement>("new-edition"),blank=get<HTMLButtonElement>("new-document");
const original=()=>get("document-filename").textContent;
function upload(filename:string,drop=false){
 const model=new File([fixture],filename);
 if(drop){
  const event=new win.Event("drop",{bubbles:true,cancelable:true});
  Object.defineProperty(event,"dataTransfer",{value:{files:[model]}});
  win.dispatchEvent(event);
 }else{
  Object.defineProperty(file,"files",{configurable:true,value:[model]});
  file.dispatchEvent(new win.Event("change",{bubbles:true}));
 }
}
try{
 const entry=await import(assets.entry);
 change(get<HTMLSelectElement>("language"),"en");
 entry.activateIfcEditor();
 const domCases=cases.filter(row=>row.decision!=="proceed-saved");
 for(const [index,row] of domCases.entries()){
  const filename="guard-base-"+index+".ifc",text="Edited name "+index;
  upload(filename);
  if((win.document.getElementById("replace-model") as HTMLDialogElement|null)?.open)get<HTMLButtonElement>("replace-model-confirm").click();
  await wait(()=>!save.disabled&&original()===filename,"Base model ready");
  change(select,"7");
  unloadState("openClean");
  if(row.protected){
   name.value=text;apply.click();
   await wait(()=>!undo.disabled&&!save.disabled,"Accepted edit");
   unloadState("acceptedEdit");
  }
  let next="guard-next-"+index+".ifc";
  if(row.intent==="sample"){next="wall.ifc";get<HTMLButtonElement>("sample").click();}
  if(row.intent==="file")upload(next);
  if(row.intent==="drop")upload(next,true);
  if(row.intent==="new"){next="model.ifc";change(chosen,"IFC4X3_ADD2");blank.focus();blank.click();}
  const dialog=win.document.getElementById("replace-model") as HTMLDialogElement|null;
  assert.equal(!!dialog?.open,row.protected,row.intent+" replacement protection");
  if(row.protected){
   assert.equal(original(),filename);
   assert.equal(name.value,text);
   assert.equal(win.document.activeElement,get("replace-model-keep"));
   assert.equal(dialog?.getAttribute("role"),"alertdialog");
   if(row.intent==="file"&&row.decision==="replace"){
    upload("competing.ifc",true);
    assert.equal(dialog?.open,true);
    get<HTMLSelectElement>("language").value="de";get<HTMLSelectElement>("language").dispatchEvent(new win.Event("change",{bubbles:true}));
    assert.equal(get<HTMLSelectElement>("language").value,"en");
   }
   if(row.decision==="keep"){
    const origin=get<HTMLButtonElement>("sample");
    if(row.intent==="sample")origin.disabled=true;
    get<HTMLButtonElement>("replace-model-keep").click();
    if(row.intent==="sample"){assert.equal(win.document.activeElement,get("view"));origin.disabled=false;}
   }
   if(row.decision==="escape"&&dialog?.dispatchEvent(new win.Event("cancel",{cancelable:true})))dialog.close();
   if(row.decision==="replace")get<HTMLButtonElement>("replace-model-confirm").click();
  }
  if(row.decision==="keep"||row.decision==="escape"){
   assert.equal(dialog?.open,false);
   assert.equal(original(),filename);
   assert.equal(name.value,text);
   assert.equal(undo.disabled,false);
   unloadState("keptUnsaved");
  }else{
   await wait(()=>!save.disabled&&original()===next,"Replacement complete");
   assert.equal(undo.disabled,true);
   unloadState("confirmedReplacement");
  }
 }
 assert.ok(new Ajv({strict:true}).compile(pendingSchema)(pending));
 const draftCases = pending.drafts;
 for(const [index,row] of draftCases.entries()){
  const filename="pending-field-base-"+index+".ifc";
  upload(filename);
  const dialog=get<HTMLDialogElement>("replace-model");
  if(dialog.open)get<HTMLButtonElement>("replace-model-confirm").click();
  await wait(()=>!save.disabled&&original()===filename,"Pending field baseline");
  change(select,"7");
  const control=row.field==="documentName"?get<HTMLInputElement>("document-name"):name;
  const baseline=control.value, pendingValue="Unapplied text "+index;
  control.value=pendingValue;
  control.dispatchEvent(new win.Event("input",{bubbles:true}));
  assert.equal(undo.disabled,true,"Unsubmitted text must not be added to history");
  if(testUnload){
   const event=new win.Event("beforeunload",{cancelable:true});
   win.dispatchEvent(event);
   assert.equal(event.defaultPrevented,true,"Unsubmitted text must protect navigation away");
  }
  let next="pending-field-next-"+index+".ifc";
  if(row.intent==="sample"){next="wall.ifc";get<HTMLButtonElement>("sample").click();}
  if(row.intent==="file")upload(next);
  if(row.intent==="drop")upload(next,true);
  if(row.intent==="new"){next="model.ifc";change(chosen,"IFC4X3_ADD2");blank.click();}
  assert.equal(dialog.open,true,row.intent+" replacement must protect unsubmitted text");
  assert.equal(original(),filename);
  if(row.decision==="keep")get<HTMLButtonElement>("replace-model-keep").click();
  if(row.decision==="escape")dialog.dispatchEvent(new win.Event("cancel",{cancelable:true}));
  if(row.decision==="replace"){
   get<HTMLButtonElement>("replace-model-confirm").click();
   await wait(()=>!save.disabled&&original()===next,"Pending field confirmed replacement");
   unloadState("confirmedReplacement");
  }else{
   assert.equal(original(),filename);
   assert.equal(control.value,pendingValue);
   control.value=baseline;
   control.dispatchEvent(new win.Event("input",{bubbles:true}));
   unloadState("openClean");
  }
 }
 const headerDraft=get<HTMLInputElement>("document-name");
 const pristineHeader=headerDraft.value;
 headerDraft.value="First header draft";
 headerDraft.dispatchEvent(new win.Event("input",{bubbles:true}));
 const pendingTitleSource=original();
 const sampleReadsBefore=sampleReads;
 get<HTMLButtonElement>("sample").click();
 const pendingTitleDialog=get<HTMLDialogElement>("replace-model");
 assert.equal(pendingTitleDialog.open,true);
 headerDraft.value="Newer header draft";
 headerDraft.dispatchEvent(new win.Event("input",{bubbles:true}));
 get<HTMLButtonElement>("replace-model-confirm").click();
 await new Promise(resolve=>setTimeout(resolve,30));
 assert.equal(sampleReads,sampleReadsBefore,"Replacement cannot start against a newer text draft");
 assert.equal(original(),pendingTitleSource,"Replacement cannot discard a newer text draft");
 assert.equal(headerDraft.value,"Newer header draft");
 headerDraft.value=pristineHeader;
 headerDraft.dispatchEvent(new win.Event("input",{bubbles:true}));
 upload("stale-base.ifc");
 await wait(()=>!save.disabled&&original()==="stale-base.ifc","Stale intent baseline");
 const beforeStale=original();
 change(select,"7");name.value="First accepted change";apply.click();
 await wait(()=>!undo.disabled&&!save.disabled,"First stale-case edit");
 upload("stale-intent.ifc");
 const staleDialog=get<HTMLDialogElement>("replace-model");assert.equal(staleDialog.open,true);
 name.value="Second accepted change";apply.click();
 await wait(()=>!apply.disabled&&!save.disabled,"Second stale-case edit");
 get<HTMLButtonElement>("replace-model-confirm").click();
 await new Promise(resolve=>setTimeout(resolve,30));
 assert.equal(original(),beforeStale);assert.equal(name.value,"Second accepted change");
 const chooser=get<HTMLDialogElement>("draft-chooser");chooser.showModal();
 upload("nested-intent.ifc",true);assert.equal(staleDialog.open,false);assert.equal(chooser.open,true);
 chooser.close();assert.equal(original(),beforeStale);
 console.log(JSON.stringify({scenarios:domCases.length,pendingFieldScenarios:draftCases.length,escapeRetains:true,undoRetained:true,staleIntentRefused:true,newerHeaderPreserved:true,nestedDialogPrevented:true}));
}finally{dom.window.close();}
