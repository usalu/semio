/** 🧩 Narrow in-memory panel extension; the old paths remain the default. */
import {readFileSync} from "node:fs";
import {resolve,dirname} from "node:path";
import {createHash} from "node:crypto";
import {plugin} from "bun";
const path=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/earlier-property-panel.ts");
const one=(source:string,before:string,after:string)=>{if(source.split(before).length!==2)throw Error("ifc.label.panel-preimage");return source.replace(before,after)};
/** 🔒 Compose only over the exact existing panel source. */
export function labelPanelOverlayV1(base:string):string {
 if(createHash("sha256").update(base).digest("hex")!=="42117813f10c43248770e808154e08ece614239d01122aad39e8798e464c6b66")throw Error("ifc.label.panel-preimage");
 let s=base;
 s=one(s,"export interface EarlierPropertyPort {",`type HeldLabelPort={capture:(revision:string,tuple:{product:bigint;relation:bigint;set:bigint;property:bigint},control:EarlierPropertyControl)=>Promise<object>;recheck:(handle:object,control:EarlierPropertyControl)=>Promise<{revision:string;value:string}>;apply:(handle:object,revision:string,tuple:{product:bigint;relation:bigint;set:bigint;property:bigint},value:string,control:EarlierPropertyControl)=>Promise<Extract<EarlierPropertyChange,{kind:"property"}>>;discard:(handle:object)=>Promise<void>};
export interface EarlierPropertyPort {
 heldLabel?:HeldLabelPort;`);
 s=one(s,' en: {fork:',' en: {revalidate:"Recheck retained draft",revalidateFailed:"The property changed or could not be rechecked. Your draft is retained.",fork:');
 s=one(s,' de: {fork:',' de: {revalidate:"Entwurf erneut prüfen",revalidateFailed:"Die Eigenschaft wurde geändert oder konnte nicht erneut geprüft werden. Ihr Entwurf bleibt erhalten.",fork:');
 s=one(s,' const checkButton=doc.createElement("button");',` const revalidateButton=doc.createElement("button");revalidateButton.type="button";revalidateButton.id="earlier-property-revalidate";revalidateButton.hidden=true;inspectButton.insertAdjacentElement("afterend",revalidateButton);
 const checkButton=doc.createElement("button");`);
 s=one(s,' let typeCount:number|undefined;',` let retained:{handle:object;key:string;port:HeldLabelPort;rechecked:boolean}|undefined,retainedFailed=false;
 let typeCount:number|undefined;`);
 s=one(s,' const cancelActive=()=>{serial++;active?.abort();active=undefined;};',` const cancelActive=()=>{serial++;active?.abort();active=undefined;};
 const dropRetained=()=>{const old=retained;retained=undefined;retainedFailed=false;if(old)void Promise.resolve().then(()=>old.port.discard(old.handle)).catch(()=>{})};`);
 s=one(s,'  if(!owner){quantityNote.hidden=true;','  if(!owner){revalidateButton.hidden=true;quantityNote.hidden=true;');
 s=one(s,'  group.hidden=!owner;',`  revalidateButton.hidden=!retained||!(phase==="stale"||phase==="checking"&&revision===undefined);revalidateButton.disabled=locked||pending||!text;if(text)revalidateButton.textContent=text.revalidate;
  group.hidden=!owner;`);
 s=one(s,'phase==="stale"?(staleDraft?text.staleDraft:text.stale)', 'phase==="stale"?(retainedFailed?text.revalidateFailed:staleDraft?text.staleDraft:text.stale)');
 s=one(s,'const reset=(nextPhase:Phase="idle")=>{cancelActive();', 'const reset=(nextPhase:Phase="idle")=>{cancelActive();dropRetained();');
 s=one(s,'}).then(proof=>{\n   if(!isCurrent())return;active=undefined;\n   if(!proof||proof.eligible!==true',`}).then(async proof=>{
   if(!isCurrent())return;
   if(!proof||proof.eligible!==true`);
 s=one(s,'(proof.kind!=="property-eligibility"||proof.value!==valueBefore))){phase="stale";renderSettled();return;}','(proof.kind!=="property-eligibility"||proof.value!==valueBefore))){active=undefined;phase="stale";renderSettled();return;}');
 s=one(s,'   eligible=key;phase="ready";renderSettled();\n  },error=>{if(isCurrent()){active=undefined;phase=failurePhase(error);if(phase!=="invalid")eligible="";renderSettled();}});',`   if(!kind&&port.heldLabel){
    dropRetained();const heldPort=port.heldLabel;
    try{const handle=await heldPort.capture(expected,tuple,{signal:controller.signal,progress:({completed,total})=>{if(isCurrent()){work=completed+" / "+total;render()}}});if(!isCurrent()){void Promise.resolve().then(()=>heldPort.discard(handle)).catch(()=>{});return}retained={handle,key,port:heldPort,rechecked:false}}
    catch{if(isCurrent()){active=undefined;eligible=key;phase="ready";renderSettled()}return}
   }
   if(!isCurrent())return;active=undefined;eligible=key;phase="ready";renderSettled();
  },error=>{if(isCurrent()){active=undefined;phase=failurePhase(error);if(phase!=="invalid")eligible="";renderSettled();}});`);
 s=one(s,' const submit=(event:Event)=>{',` const revalidate=()=>{
  const held=retained,row=currentRow();
  if(disposed||!owner||!language||locked||busy()||phase!=="stale"||revision!==undefined||!held||!row||row.value.kind!=="label"||held.key!==rowKey(row))return;
  const captured={...owner},key=selected,before=row.value.value,priorDraft=draft,hadFocus=doc.activeElement===revalidateButton,controller=new AbortController(),token=++serial;active=controller;phase="checking";retainedFailed=false;render();
  const current=()=>!disposed&&serial===token&&sameOwner(owner,captured)&&!controller.signal.aborted&&retained===held&&selected===key&&revision===undefined&&draft===priorDraft;
  void Promise.resolve().then(()=>held.port.recheck(held.handle,{signal:controller.signal,progress:({completed,total})=>{if(current()){work=completed+" / "+total;render()}}})).then(proof=>{
   if(!current())return;active=undefined;
   if(!proof||typeof proof.revision!=="string"||!proof.revision||proof.value!==before){retainedFailed=true;phase="stale";renderSettled();return}
   revision=proof.revision;eligible=key;held.rechecked=true;phase="ready";renderSettled();if(hadFocus&&!value.readOnly)value.focus();
  },()=>{if(current()){active=undefined;retainedFailed=true;phase="stale";renderSettled()}});
 };
 const submit=(event:Event)=>{`);
 s=one(s,'return edit.kind==="setPrivateScalar"?port.editPrivateScalarAtRevision(expected,edit,{signal:controller.signal}):port.editPropertyAtRevision(expected,edit,{signal:controller.signal});',`return edit.kind==="setPrivateScalar"?port.editPrivateScalarAtRevision(expected,edit,{signal:controller.signal}):retained?.rechecked&&retained.key===rowKey(row)?retained.port.apply(retained.handle,expected,tuple,edit.value,{signal:controller.signal}):port.editPropertyAtRevision(expected,edit,{signal:controller.signal});`);
 s=one(s,'   reset("applied");renderSettled();if(change.unchanged)return;try{onCommit({owner:captured,revision:expected,edit,change});}',`   if(retained?.rechecked)retained=undefined;reset("applied");renderSettled();if(change.unchanged)return;try{onCommit({owner:captured,revision:expected,edit,change});}`);
 s=one(s,'  },error=>{if(isCurrent()){active=undefined;phase=failurePhase(error);if(phase!=="invalid")eligible="";renderSettled();}});\n };\n const fork=()=>',`  },error=>{if(isCurrent()){active=undefined;phase=failurePhase(error);if(phase!=="invalid"){eligible="";if(retained?.rechecked){retained.rechecked=false;revision=undefined;retainedFailed=true;phase="stale"}}renderSettled();}});
 };
 const fork=()=>`);
 s=one(s,'switchGuard(selector,()=>{forkMode=false;eligible="";selected=target;', 'switchGuard(selector,()=>{dropRetained();forkMode=false;eligible="";selected=target;');
 s=one(s,'switchGuard(origin,()=>{forkMode=false;eligible="";page=nextPage;', 'switchGuard(origin,()=>{dropRetained();forkMode=false;eligible="";page=nextPage;');
 s=one(s,'cancelActive();eligible="";phase="cancelled";render();if(hadFocus)inspectButton.focus();', 'cancelActive();eligible="";phase=retained&&revision===undefined?"stale":"cancelled";retainedFailed=!!retained&&revision===undefined;render();if(hadFocus)(retained&&revision===undefined?revalidateButton:inspectButton).focus();');
 s=one(s,' forkCancel.addEventListener("click",', ' revalidateButton.addEventListener("click",revalidate);\n forkCancel.addEventListener("click",');
 s=one(s,'cancel.remove();checkButton.remove();typeNote.remove();', 'cancel.remove();revalidateButton.remove();checkButton.remove();typeNote.remove();');
 s=one(s,'  cancelActive();revision=undefined;eligible="";typeCount=undefined;forkMode=false;phase="stale";render();', '  cancelActive();if(retained)retained.rechecked=false;retainedFailed=false;revision=undefined;eligible="";typeCount=undefined;forkMode=false;phase="stale";render();');
 return s;
}
export function registerLabelPanelV1(){
 const source=labelPanelOverlayV1(readFileSync(path,"utf8"));
 plugin({name:"held-label-panel-v1",setup(build){build.onLoad({filter:new RegExp("^"+path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$")},()=>({contents:source,loader:"ts",resolveDir:dirname(path)}))}});
}
