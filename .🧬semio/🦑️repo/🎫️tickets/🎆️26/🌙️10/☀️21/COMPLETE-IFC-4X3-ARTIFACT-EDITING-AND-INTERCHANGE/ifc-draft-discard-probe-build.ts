/** 🔬 Captures selection guard evidence in a ticket-only diagnostic browser build. */
import assert from "node:assert/strict";
import {resolve,dirname,sep} from "node:path";
import {pathToFileURL} from "node:url";
import {createHash} from "node:crypto";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const app=resolve(root,"app.ts"),out=resolve(process.argv[2]??"");
assert.ok(out.startsWith(resolve(import.meta.dirname,"🗑️generated")+sep));
const source=await Bun.file(app).text();
assert.equal(createHash("sha256").update(source).digest("hex"),"ed015bf45ee2ad09438bbaec35971f4950abce8688cb25b5a9bf99f38108403a");
const match=source.match(/^function validOrdinaryIntent\(i:OrdinaryIntent\):boolean \{[^\n]+\}$/mu);
assert.ok(match);
const instrumented=`function validOrdinaryIntent(i:OrdinaryIntent):boolean {
  const draft=captureDiagnosticDraft();
  const checks={
    origin:i.origin.isConnected,model:model===i.owner,view:(i.owner.typePreview?.view??placedPreview(i.owner))===i.view,
    edit:editIdentity===i.edit,entity:entity.value===i.selected,committed:committedEntity===i.selected,
    generation:pickGeneration===i.generation,epoch:diagnosticDraftEpoch===i.draftEpoch,
    draft:!!draft&&sameDiagnosticDraft(i.draft,draft),
    enabled:!entity.disabled,target:i.owner.entities.has(i.target),
    modal:!replaceModel.open&&!draftChooser.open&&!recoveryPanel.isOpen(),fresh:i.fresh(),
  };
  if(!Object.values(checks).every(Boolean))console.log("IFC_DRAFT_PROBE",JSON.stringify({checks,selected:entity.value,target:i.target,
    inputs:draft?.controls.flatMap((row,index)=>row.value!==i.draft.controls[index]?.value?[[row.node.id,i.draft.controls[index]?.value,row.value]]:[])}));
  return Object.values(checks).every(Boolean);
}`;
const original=Bun.build.bind(Bun);
Bun.build=options=>original({...options,plugins:[...(options.plugins??[]),{name:"draft-selection-diagnostic",setup(builder){
  builder.onLoad({filter:/app[.]ts$/u},({path})=>path===app?{contents:source.replace(match[0],()=>instrumented).replace("if(target===name||target===field||target===propertySelector||form&&relevantFormIds.has(form.id))diagnosticDraftEpoch++;","if(target===name||target===field||target===propertySelector||form&&relevantFormIds.has(form.id)){diagnosticDraftEpoch++;console.log('IFC_DRAFT_PROBE',JSON.stringify({event:event.type,target:target.id,open:diagnosticDialog.open,epoch:diagnosticDraftEpoch,value:target instanceof HTMLInputElement?target.value:undefined}));}"),loader:"ts",resolveDir:dirname(app)}:undefined);
}}]});
try {await import(pathToFileURL(resolve(root,"build.ts")).href);}
finally {Bun.build=original;}
