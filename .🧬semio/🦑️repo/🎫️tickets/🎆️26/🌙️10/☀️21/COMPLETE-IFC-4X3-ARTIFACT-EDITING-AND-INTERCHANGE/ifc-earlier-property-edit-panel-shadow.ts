import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {plugin} from "bun";
export const path=resolve(import.meta.dirname,"ifc-earlier-property-panel.ts");
const input=readFileSync(path,"utf8");
if(createHash("sha256").update(input).digest("hex")!=="f2f2a6031f67ab073c33b7457412e9f5ffbc578f9fc1c4610e03a7f26db514d8")throw Error("R158 panel changed");
const replace=(s:string,before:string,after:string)=>{if(s.split(before).length!==2)throw Error("edit panel anchor: "+before.slice(0,100));return s.replace(before,after);};
const renamed=input.replace("Property inspection limit reached","Property operation limit reached");
let source=replace(renamed,' editPropertyAtRevision(revision: string, edit: EarlierPropertyEdit, control: EarlierPropertyControl): Promise<EarlierPropertyChange>;',' checkPrivateLabel(revision:string, tuple:{product:bigint;set:bigint;relation:bigint;property:bigint}, requestId:string, control:EarlierPropertyControl):Promise<{kind:"property-eligibility";revision:string;requestId:string;product:bigint;set:bigint;relation:bigint;property:bigint;value:string;eligible:true}>;\n editPropertyAtRevision(revision: string, edit: EarlierPropertyEdit, control: EarlierPropertyControl): Promise<EarlierPropertyChange>;');
source=replace(source,'| "failed" | "limited" | "cancelled"','| "failed" | "limited" | "checking" | "stale" | "invalid" | "ineligible" | "cancelled"');
source=replace(source,'inspect:"Inspect properties", cancel:', 'inspect:"Inspect properties", check:"Check editing", checking:"Checking edit eligibility", ineligible:"This property cannot be edited.", stale:"Selection or revision changed. Inspect again.", invalid:"The value is invalid or too long.", cancel:');
source=replace(source,'inspect:"Eigenschaften untersuchen", cancel:', 'inspect:"Eigenschaften untersuchen", check:"Bearbeitung prüfen", checking:"Bearbeitbarkeit wird geprüft", ineligible:"Diese Eigenschaft kann nicht bearbeitet werden.", stale:"Auswahl oder Version geändert. Erneut prüfen.", invalid:"Der Wert ist ungültig oder zu lang.", cancel:');
source=replace(source,' let owner: EarlierPropertyOwner | undefined,language:',` const checkButton=doc.createElement("button");checkButton.type="button";checkButton.id="earlier-property-check";checkButton.hidden=true;inspectButton.insertAdjacentElement("afterend",checkButton);
 let eligible="";
 let owner: EarlierPropertyOwner | undefined,language:`);
source=replace(source,'if(!owner){cancel.hidden=true;return;}','if(!owner){cancel.hidden=true;checkButton.hidden=true;return;}');
source=replace(source,'const busy=()=>phase==="querying"||phase==="applying";','const busy=()=>phase==="querying"||phase==="applying"||phase==="checking";');
source=replace(source,'  const text=language && propertyLabels[language],pending=busy(),row=currentRow();','  const text=language && propertyLabels[language],pending=busy(),row=currentRow(),canEdit=!!row&&allowEditing&&eligible===rowKey(row);');
source=replace(source,'  if(text){inspectButton.textContent=text.inspect;cancel.textContent=text.cancel;', '  checkButton.hidden=!allowEditing||!row||row.ownership.kind!=="occurrence"||row.value.kind!=="label";checkButton.disabled=locked||pending||!revision||!text;if(text)checkButton.textContent=text.check;\n  if(text){inspectButton.textContent=text.inspect;cancel.textContent=text.cancel;');
source=replace(source,'(item.editable&&allowEditing?"":text?', '(eligible===rowKey(item)&&allowEditing?"":text?');
source=replace(source,'value.readOnly=locked||pending||!allowEditing||!row?.editable;apply.disabled=locked||pending||!allowEditing||!row?.editable','value.readOnly=locked||pending||!canEdit;apply.disabled=locked||pending||!canEdit');
source=replace(source,'phase==="querying"?text.loading+(work?" · "+work:""):phase==="applying"?text.applying:', 'phase==="querying"?text.loading+(work?" · "+work:""):phase==="checking"?text.checking+(work?" · "+work:""):phase==="applying"?text.applying:phase==="stale"?text.stale:phase==="invalid"?text.invalid:phase==="ineligible"?text.ineligible:');
source=replace(source,'row&&(!row.editable||!allowEditing)?text.readOnly','row&&!canEdit?text.readOnly');
source=replace(source,'const reset=(nextPhase:Phase="idle")=>{cancelActive();phase=nextPhase;', 'const reset=(nextPhase:Phase="idle")=>{cancelActive();eligible="";phase=nextPhase;');
source=replace(source,' const submit=(event:Event)=>{',` const failurePhase=(error:unknown):Phase=>{
  const code=error instanceof Error?error.message:"";
  return code==="ifc.label.capacity"||code==="ifc.label.limit"?"limited":code==="ifc.label.stale"||code.endsWith(".stale-revision")?"stale":["ifc.label.input","ifc.label.payload","ifc.label.unicode","ifc.label.length","ifc.label.exchange-length","ifc.label.type"].includes(code)?"invalid":["ifc.label.shared","ifc.label.owner","ifc.label.relation","ifc.label.set","ifc.label.occurrence","ifc.label.identity"].includes(code)?"ineligible":"failed";
 };
 const check=()=>{
  const row=currentRow();if(disposed||!owner||!language||locked||busy()||!allowEditing||!revision||!row||row.ownership.kind!=="occurrence"||row.value.kind!=="label")return;
  const captured={...owner},expected=revision,key=rowKey(row),valueBefore=row.value.value,port=portFor(captured.session);
  if(!port){phase="failed";render();return;}
  const tuple={product:captured.product,set:row.set,relation:row.ownership.relation,property:row.property},controller=new AbortController(),token=++serial,requestId=token.toString();active=controller;eligible="";phase="checking";render();
  const isCurrent=()=>!disposed&&serial===token&&sameOwner(owner,captured)&&!controller.signal.aborted&&selected===key&&revision===expected;
  void Promise.resolve().then(()=>{if(!isCurrent())throw Error("ifc.label.stale");return port.checkPrivateLabel(expected,tuple,requestId,{signal:controller.signal,progress:event=>{if(isCurrent()){work=event.completed+" / "+event.total;render();}}});}).then(proof=>{
   if(!isCurrent())return;active=undefined;
   if(!proof||proof.kind!=="property-eligibility"||proof.eligible!==true||proof.revision!==expected||proof.requestId!==requestId||proof.product!==tuple.product||proof.set!==tuple.set||proof.relation!==tuple.relation||proof.property!==tuple.property||proof.value!==valueBefore){phase="stale";renderSettled();return;}
   eligible=key;phase="ready";renderSettled();
  },error=>{if(isCurrent()){active=undefined;phase=failurePhase(error);if(phase!=="invalid")eligible="";renderSettled();}});
 };
 const submit=(event:Event)=>{`);
source=replace(source,'!allowEditing||!row?.editable||row.ownership.kind','!allowEditing||!row||eligible!==rowKey(row)||row.ownership.kind');
source=replace(source,'},()=>{if(isCurrent()){active=undefined;phase="failed";renderSettled();}});','},error=>{if(isCurrent()){active=undefined;phase=failurePhase(error);if(phase!=="invalid")eligible="";renderSettled();}});');
source=replace(source,'const previousPage=()=>{if(owner&&page>0){page--;','const previousPage=()=>{if(owner&&page>0){eligible=\"\";page--;');
source=replace(source,'const nextPage=()=>{if(owner&&(page+1)*pageSize<rows.length){page++;','const nextPage=()=>{if(owner&&(page+1)*pageSize<rows.length){eligible=\"\";page++;');
source=replace(source,'const select=()=>{if(!owner)return;selected=selector.value;', 'const select=()=>{if(!owner)return;eligible="";selected=selector.value;');
source=replace(source,'inspectButton.addEventListener("click",inspect);', 'checkButton.addEventListener("click",check);inspectButton.addEventListener("click",inspect);');
source=replace(source,'cancel.remove();};', 'cancel.remove();checkButton.remove();};');
export {source};
export const postimage=createHash("sha256").update(source).digest("hex");
export function register():void {plugin({name:"earlier-property-edit-panel",setup(build){build.onLoad({filter:/ifc-earlier-property-panel[.]ts$/},args=>args.path===path?{contents:source,loader:"ts"}:undefined);}});}
