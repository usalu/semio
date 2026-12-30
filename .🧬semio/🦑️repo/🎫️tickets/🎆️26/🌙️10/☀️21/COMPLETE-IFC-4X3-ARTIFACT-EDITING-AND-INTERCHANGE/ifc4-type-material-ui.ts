/** 🛁 Ticket-only selected IFC4 type material UI. */
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {typeMaterialTransportUpdates} from "./ifc4-type-material-transport.ts";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const one=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("type material UI anchor "+a);return s.replace(a,()=>b)};
export function typeMaterialUpdates(){
 const updates=typeMaterialTransportUpdates(),appPath=resolve(root,"app.ts"),panelPath=resolve(root,"material-panel.ts"),inspectorPath=resolve(root,"material-inspector.ts"),editionPath=resolve(root,"edition.ts"),workerPath=resolve(root,"edition-worker.ts");
 let app=readFileSync(appPath,"utf8"),panel=readFileSync(panelPath,"utf8"),inspector=readFileSync(inspectorPath,"utf8"),edition=updates.get(editionPath)!,worker=updates.get(workerPath)!;
 edition=one(edition,'typeName: string; name: string | undefined;','typeName: string; materialType?: boolean; name: string | undefined;');
 worker=one(worker,'id: entity.id, globalId, typeName: entity.name, name: value?.kind','id: entity.id, globalId, typeName: entity.name, materialType:!entity.complex?.length && ifc4IsSubtype(entity.name,"IFCTYPEOBJECT"), name: value?.kind');
 inspector=one(inspector,'renameable?:{revision:string;relation:bigint;material:bigint;value:string}', 'renameable?:{revision:string;relation:bigint;material:bigint;value:string;occurrences?:number}');
 panel=one(panel,'      : assignments.length ? "" : text.empty;','      : current.inspection.renameable?.occurrences !== undefined ? (context.language==="de" ? "Typmaterial · " + current.inspection.renameable.occurrences + " Vorkommen betroffen" : "Type material · " + current.inspection.renameable.occurrences + (current.inspection.renameable.occurrences===1 ? " occurrence affected" : " occurrences affected")) : assignments.length ? "" : text.empty;');
 app=one(app,'typeProduct: boolean };','typeProduct: boolean; materialType?: boolean };');
 app=one(app,'typeName: row.typeName, typeProduct: false, fields','typeName: row.typeName, typeProduct: false, materialType: row.materialType === true, fields');
 app=one(app,': model && source?.edition==="IFC2X3" && selected ? {model,selected:String(selected.id),revision:editIdentity,selectionIsType:false}:undefined;',': model && source?.edition==="IFC2X3" && selected ? {model,selected:String(selected.id),revision:editIdentity,selectionIsType:false}: model && source?.edition==="IFC4" && selected?.materialType ? {model,selected:String(selected.id),revision:editIdentity,selectionIsType:true}:undefined;');
 const inspect=`  if(current&&source?.edition==="IFC4"&&selected?.materialType&&!materialButton.disabled){
    const form=element<HTMLFormElement>("material-create-form");if(!element("material-view").hidden&&dirtySelectionForms.has(form)){element<HTMLInputElement>("material-create-name").focus();setStatus("materialDraft");return;}if(materials.close())return;
    const key={model:current,selected:String(selected.id),revision:editIdentity,selectionIsType:true},token=crypto.randomUUID();
    void operate("inspectingMaterials",async control=>{try{const result=await source.session.inspectPrivateTypeMaterial(selected.id,token,control);control.signal.throwIfAborted();materials.publish(key,{assignments:[{scope:"type",relationId:result.relation,material:{id:result.material,className:"IFCMATERIAL",name:result.value,attributes:[],children:[]}}],diagnostics:[],renameable:{revision:result.revision,relation:result.relation,material:result.material,value:result.value,occurrences:result.occurrences}})}catch(error){if(control.signal.aborted)throw error;if(!(error instanceof Error)||!error.message.startsWith("ifc.type-material."))throw error;materials.publish(key,{assignments:[],diagnostics:[locale==="de"?"Das Typmaterial ist gemeinsam verwendet oder für diese Bearbeitung nicht verfügbar.":"The type material is shared or unavailable for this edit."]})}});return;
  }
`;
 app=one(app,'  if(current&&source?.edition==="IFC2X3"&&selected&&!materialButton.disabled){',inspect+'  if(current&&source?.edition==="IFC2X3"&&selected&&!materialButton.disabled){');
 const rename=`  if(change.kind==="rename"&&current&&source?.edition==="IFC4"&&selected?.materialType&&!materialButton.disabled){const form=element<HTMLFormElement>("material-create-form"),submitted=captureSubmittedForm(current,form),command={kind:"setPrivateTypeMaterial" as const,type:selected.id,relation:change.relation,material:change.material,value:change.value};void operate("applying",async control=>{const result=await source.session.editPrivateTypeMaterialAtRevision(change.revision,command,control);if(!("kind" in result)||result.kind!=="type-material")throw Error("ifc.type-material.stale");if(submitted.fresh()){submitted.consumeEquivalent();materials.acceptedRename(change.relation,change.material,change.value)}if(!result.unchanged)showEditionEdit(current,result,command)});return;}
`;
 app=one(app,'  if(change.kind==="rename"){if(!current||source?.edition!=="IFC2X3"',rename+'  if(change.kind==="rename"){if(!current||source?.edition!=="IFC2X3"');
 app=one(app,'change.kind==="material-name"&&earlierProperties.hasDraft()','(change.kind==="material-name"||change.kind==="type-material")&&earlierProperties.hasDraft()');
 app=one(app,'change.kind==="fork-property"||change.kind==="material-name"))','change.kind==="fork-property"||change.kind==="material-name"||change.kind==="type-material"))');
 updates.set(appPath,app);updates.set(panelPath,panel);updates.set(inspectorPath,inspector);updates.set(editionPath,edition);updates.set(workerPath,worker);return updates;
}
