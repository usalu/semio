import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
export const app=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts");
const hash=(s:string)=>createHash("sha256").update(s).digest("hex");
function replace(s:string,a:string,b:string){if(s.indexOf(a)<0||s.indexOf(a)!==s.lastIndexOf(a))throw Error("ifc.r336.anchor: "+a.slice(0,100));return s.replace(a,b)}
/** 🧭 Protect the unsubmitted depth draft across guarded navigation. */
export function apply(base:string){
 if(hash(base)!=="bf3a99b5292e4426cd717e362c671c9c9e8d8e9697a35e0a8a14a22b96e98632")throw Error("ifc.r336.preimage");
 let s=base;
 s=replace(s,'target===name||target===documentName||target===field||target===propertySelector||!!form','target===depthInput||target===name||target===documentName||target===field||target===propertySelector||!!form');
 s=replace(s,'if(target===name||target===field||target===propertySelector||form&&relevantFormIds.has(form.id))diagnosticDraftEpoch++;','if(target===depthInput||target===name||target===field||target===propertySelector||form&&relevantFormIds.has(form.id))diagnosticDraftEpoch++;');
 s=replace(s,'[name,field,propertySelector,propertyValue,','[depthInput,name,field,propertySelector,propertyValue,');
 s=replace(s,'if(gridAxisDirty(current))return true;','if(depthInput.value!==""||gridAxisDirty(current))return true;');
 s=replace(s,'function commitSelection(target:string):void {\n  showEntityPage(target);','function commitSelection(target:string):void {\n  if(target!==committedEntity)clearDepthDraft();\n  showEntityPage(target);');
 s=replace(s,'  earlierProperties.update(undefined, locale, true);\n  if (model && model.source.edition','  clearDepthDraft();\n  earlierProperties.update(undefined, locale, true);\n  if (model && model.source.edition');
 s=replace(s,'if (accept && fresh) replayEdit(intent.kind);','if (accept && fresh) { clearDepthDraft(); replayEdit(intent.kind); }');
 s=replace(s,'depthInput.disabled=depthApply.disabled=locked||opening||!depthVisible;', 'const depthReady=!!model&&!!source&&source.edition==="IFC4"&&!!source.session.revision&&!!model.placed&&entity.value===committedEntity&&!!committedEntity&&!model.visibility&&!model.isolation&&!model.typePreview&&!needsSelectedBody(model,committedEntity);depthInput.disabled=locked||opening||!depthVisible;depthApply.disabled=depthInput.disabled||!depthReady||!depthDraftValue();');
 s=replace(s,'depthApply.onclick=()=>{',"function clearDepthDraft():void {if(depthInput.value!==\"\"){depthInput.value=\"\";diagnosticDraftEpoch++;refreshUnloadProtection();}}\nfunction depthDraftValue():string|undefined {const raw=depthInput.value.trim(),decimal=locale===\"de\"?raw.replace(\",\",\".\"):raw,value=/^\\d+$/.test(decimal)?decimal+\".\":decimal;return value.length<=128&&/^(?:\\d+\\.\\d*|\\d*\\.\\d+)(?:[Ee][+-]?\\d+)?$/.test(value)&&Number.isFinite(Number(value))&&Number(value)>0?value:undefined;}\ndepthInput.addEventListener(\"input\",updateControls);depthInput.addEventListener(\"keydown\",event=>{if(event.key===\"Enter\"&&!event.isComposing&&!depthApply.disabled){event.preventDefault();depthApply.click();}});\ndepthApply.onclick=()=>{if(depthApply.disabled||!depthDraftValue())return;");
 s=replace(s,'loaded=current&&selectedPreviewBases.get(current),raw=depthInput.value.trim(),decimal=locale==="de"?raw.replace(",","."):raw,value=/^\\d+$/.test(decimal)?decimal+".":decimal','loaded=current&&selectedPreviewBases.get(current),value=depthDraftValue()!');
 s=replace(s,'if(accepted)depthInput.value=""','if(accepted)clearDepthDraft()');
 s=replace(s,'change.kind==="material-name"||change.kind==="type-material"||change.kind==="material-replacement")&&earlierProperties.hasDraft()','change.kind==="material-name"||change.kind==="type-material"||change.kind==="material-replacement"||change.kind==="column-depth")&&earlierProperties.hasDraft()');
 return s;
}
export function updates(){return new Map([[app,apply(readFileSync(app,"utf8"))]])}
