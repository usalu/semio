/** 🗂️ Project earlier IFC hierarchies using each edition's own catalog and native STEP graph. */
import { ifc4AttributeDeclarations,ifc4IsSubtype } from "../../../../4️⃣4/🪆️subsets/✳️any/🧬️schema/📚️catalog/🟦️.ts";
import type { IfcSnapshot as Ifc4Snapshot,IfcValue as Ifc4Value } from "../../../../4️⃣4/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts";
import { ifc2x3AttributeDeclarations,ifc2x3IsSubtype } from "../../../../🔖️2x3/🪆️subsets/🧱️base/🧬️schema/📚️catalog/🟦️.ts";
import type { Ifc2x3Snapshot,Part21Value } from "../../../../🔖️2x3/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/🟦️.ts";
import type { SpatialIndex } from "./spatial-index.ts";
import type { EarlierIfcEdition } from "./edition.ts";

type Value=Ifc4Value|Part21Value;
type Row={id:bigint;name:string;args:Value[]};
type Association={parent:string;relationship:bigint;priority:number};
type Progress=(phase:string,completed:number,total:number)=>void;
const relations=new Map([
 ["IFCRELAGGREGATES",{parent:"RELATINGOBJECT",children:"RELATEDOBJECTS",priority:2}],
 ["IFCRELNESTS",{parent:"RELATINGOBJECT",children:"RELATEDOBJECTS",priority:2}],
 ["IFCRELCONTAINEDINSPATIALSTRUCTURE",{parent:"RELATINGSTRUCTURE",children:"RELATEDELEMENTS",priority:1}]
]);
const reference=(value:Value|undefined):bigint|undefined=>value?.kind==="reference"||value?.kind==="ref"?value.value:undefined;
const list=(value:Value|undefined):Value[]|undefined=>value?.kind==="aggregate"?value.value:value?.kind==="list"?value.values:undefined;

/** 🧭 Traverse native rows without constructing a second document or coercing editions. */
export function projectEarlierIfcSpatial(edition:EarlierIfcEdition,model:Ifc4Snapshot|Ifc2x3Snapshot,progress:Progress=()=>{}):SpatialIndex{
 const is4=edition==="IFC4";
 if(is4?!("entities" in model):!("document" in model))throw Error("spatial.edition");
 const source=is4?(model as Ifc4Snapshot).entities:(model as Ifc2x3Snapshot).document.instances;
 const rowAt=(index:number):Row|undefined=>{
  if(is4){const entity=(source as Ifc4Snapshot["entities"])[index]!;return entity.complex?.length?undefined:{id:entity.id,name:entity.name,args:entity.args};}
  const instance=(source as Ifc2x3Snapshot["document"]["instances"])[index]!;
  if(instance.entities.length!==1)return undefined;
  const entity=instance.entities[0]!;return{id:instance.id,name:entity.typeName,args:entity.arguments};
 };
 const subtype=is4?ifc4IsSubtype:ifc2x3IsSubtype,declarations=is4?ifc4AttributeDeclarations:ifc2x3AttributeDeclarations;
 const fields=new Map<string,Map<string,number>>();
 const field=(row:Row,name:string):Value|undefined=>{
  let cached=fields.get(row.name);
  if(!cached){cached=new Map((declarations(row.name)??[]).map((field,index)=>[field.name.toUpperCase(),index]));fields.set(row.name,cached);}
  const index=cached.get(name);return index===undefined?undefined:row.args[index];
 };
 const nodes=new Set<string>(),typeCache=new Map<string,boolean>();
 for(let i=0;i<source.length;i++){
  if(i%1024===0)progress("spatial-entities",i,source.length);
  const row=rowAt(i);if(!row)continue;
  let include=typeCache.get(row.name);
  if(include===undefined){include=subtype(row.name,is4?"IFCCONTEXT":"IFCPROJECT")||subtype(row.name,"IFCPRODUCT");typeCache.set(row.name,include);}
  if(include)nodes.add(String(row.id));
 }
 const associations=new Map<string,Association>();let scanned=0;
 for(let i=0;i<source.length;i++){
  if(i%1024===0)progress("spatial-relationships",i,source.length);
  const row=rowAt(i),declaration=row&&relations.get(row.name);if(!row||!declaration)continue;
  const parentId=reference(field(row,declaration.parent)),children=list(field(row,declaration.children));
  if(parentId===undefined||!children)continue;
  const parent=String(parentId);if(!nodes.has(parent))continue;
  for(const entry of children){
   if(++scanned%1024===0)progress("spatial-members",scanned,0);
   const id=reference(entry);if(id===undefined)continue;const child=String(id);
   if(child===parent||!nodes.has(child))continue;
   const prior=associations.get(child);
   if(prior&&(prior.priority>declaration.priority||prior.priority===declaration.priority&&prior.relationship<row.id))continue;
   associations.set(child,{parent,relationship:row.id,priority:declaration.priority});
  }
 }
 const visited=new Map<string,number>();let path=0;
 for(const id of nodes){
  if(visited.has(id))continue;path++;let child=id;
  while(!visited.has(child)){
   if(++scanned%1024===0)progress("spatial-ancestry",visited.size,nodes.size);
   visited.set(child,path);const association=associations.get(child);if(!association)break;
   if(visited.get(association.parent)===path){associations.delete(child);break;}
   child=association.parent;
  }
 }
 const parentById=new Map<string,string>(),childrenById=new Map<string,string[]>();
 for(const id of nodes){
  if(++scanned%1024===0)progress("spatial-index",parentById.size,nodes.size);
  const parent=associations.get(id)?.parent??"";parentById.set(id,parent);
  const children=childrenById.get(parent);if(children)children.push(id);else childrenById.set(parent,[id]);
 }
 progress("spatial-complete",nodes.size,nodes.size);
 return{parentById,childrenById};
}
