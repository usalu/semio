/** 🛁 Read-only inherited material and explicit type navigation. */
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {inheritedTransportUpdates} from "./ifc4-inherited-material-transport.ts";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const one=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("inherited material UI anchor "+a);return s.replace(a,()=>b)};
export function inheritedMaterialUpdates(){
 const updates=inheritedTransportUpdates(),appPath=resolve(root,"app.ts"),panelPath=resolve(root,"material-panel.ts"),inspectorPath=resolve(root,"material-inspector.ts"),editionPath=resolve(root,"edition.ts"),workerPath=resolve(root,"edition-worker.ts");
 let app=readFileSync(appPath,"utf8"),panel=readFileSync(panelPath,"utf8"),inspector=readFileSync(inspectorPath,"utf8"),edition=updates.get(editionPath)!,worker=updates.get(workerPath)!;
 edition=one(edition,'materialType?: boolean; name:','materialType?: boolean; materialOccurrence?: boolean; name:');
 worker=one(worker,'materialType:!entity.complex?.length && ifc4IsSubtype(entity.name,"IFCTYPEOBJECT"), name:','materialType:!entity.complex?.length && ifc4IsSubtype(entity.name,"IFCTYPEOBJECT"), materialOccurrence:!entity.complex?.length && ifc4IsSubtype(entity.name,"IFCOBJECT") && !ifc4IsSubtype(entity.name,"IFCTYPEOBJECT"), name:');
 inspector=one(inspector,'export type IfcMaterialInspection = { renameable?:','export type IfcMaterialInspection = { inherited?:{type:bigint;typeRelation:bigint}; renameable?:');
 panel=one(panel,'export function createMaterialPanel(elements: Elements, edit: (change: MaterialEdit) => void) {','export function createMaterialPanel(elements: Elements, edit: (change: MaterialEdit) => void, navigateType: (type:bigint,origin:HTMLButtonElement,fresh:()=>boolean)=>void) {');
 panel=one(panel,'  let choicePage = 0;','  let choicePage = 0;\n  const openType=elements.view.ownerDocument.createElement("button");openType.type="button";openType.id="material-open-type";openType.hidden=true;elements.status.after(openType);openType.onclick=()=>{const captured=state,type=captured?.inspection.inherited?.type;if(!captured||type===undefined||openType.disabled)return;navigateType(type,openType,()=>state===captured&&!!matches(captured.key,context.key)&&!openType.hidden)};');
 panel=one(panel,'    elements.view.hidden = !state;','    elements.view.hidden = !state;\n    openType.hidden=!state?.inspection.inherited;openType.disabled=context.locked||!state||!matches(state.key,context.key);');
 panel=one(panel,'    const text = labels[context.language];\n    let node =','    const text = labels[context.language];\n    if(current.inspection.inherited)openType.textContent=(context.language==="de"?"Materialtyp öffnen #":"Open material type #")+current.inspection.inherited.type;\n    let node =');
 app=one(app,'typeProduct: boolean; materialType?: boolean };','typeProduct: boolean; materialType?: boolean; materialOccurrence?: boolean };');
 app=one(app,'typeProduct: false, materialType: row.materialType === true, fields','typeProduct: false, materialType: row.materialType === true, materialOccurrence: row.materialOccurrence === true, fields');
 app=one(app,': model && source?.edition==="IFC4" && selected?.materialType ? {model,selected:String(selected.id),revision:editIdentity,selectionIsType:true}:undefined;',': model && source?.edition==="IFC4" && (selected?.materialType||selected?.materialOccurrence) ? {model,selected:String(selected.id),revision:editIdentity,selectionIsType:!!selected.materialType}:undefined;');
 app=one(app,'}, editMaterial);','}, editMaterial, (type,origin,fresh)=>{const owner=model;if(!owner||!owner.entities.has(String(type)))return;requestNavigationSelection(String(type),origin,()=>model===owner&&fresh());});');
 const inspect=`  if(current&&source?.edition==="IFC4"&&selected?.materialOccurrence&&!materialButton.disabled){
    if(materials.close())return;
    const key={model:current,selected:String(selected.id),revision:editIdentity,selectionIsType:false},token=crypto.randomUUID();
    void operate("inspectingMaterials",async control=>{try{const result=await source.session.inspectInheritedTypeMaterial(selected.id,token,control);control.signal.throwIfAborted();materials.publish(key,{assignments:[{scope:"type",relationId:result.relation,typeId:result.type,typeRelationId:result.typeRelation,material:{id:result.material,className:"IFCMATERIAL",name:result.value,attributes:[],children:[]}}],diagnostics:[],inherited:{type:result.type,typeRelation:result.typeRelation}})}catch(error){if(control.signal.aborted)throw error;if(!(error instanceof Error)||!error.message.startsWith("ifc.inherited-material.")&&!error.message.startsWith("ifc.type-material."))throw error;materials.publish(key,{assignments:[],diagnostics:[locale==="de"?"Das geerbte Material ist mehrdeutig oder für diese Ansicht nicht verfügbar.":"The inherited material is ambiguous or unavailable for this view."]})}});return;
  }
`;
 app=one(app,'  if(current&&source?.edition==="IFC4"&&selected?.materialType&&!materialButton.disabled){',inspect+'  if(current&&source?.edition==="IFC4"&&selected?.materialType&&!materialButton.disabled){');
 updates.set(appPath,app);updates.set(panelPath,panel);updates.set(inspectorPath,inspector);updates.set(editionPath,edition);updates.set(workerPath,worker);return updates;
}
