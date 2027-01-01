/** 🧭 Binds an authored outward solid and positive texture to one current represented type mesh. */
import { certifyConvexOutward,certifyIfcConvexOutward,certifyIfcOpenWinding } from "./ifc-convex-outward.ts";
import { IfcStepError,ifcCheckpoint,parseIfc4x3Step } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import { IfcGeometryGraph,ifcIdentity } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry.ts";
import { previewIfc4x3Type,type IfcTypePreviewMesh } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/type-preview.ts";

import { decodeIfc4x3IndexedTextureMapFromGraph } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/indexed-uv.ts";
import { decodeIfc4x3PixelTextureFromGraph } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/pixel-texture.ts";

import { ifcGeometryEntity,ifcGeometryFieldSteps } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry/source.ts";
import { runIfcIoSteps,type IfcIoControl } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/control.ts";
import { ifcIsSubtype } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/📚️catalog/🟦️.ts";
import type { IfcEntity } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts";

import { IfcStepReader } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step-reader.ts";
import { prepareIfcStepSource } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step-source.ts";

type Guard=Readonly<{signal:AbortSignal;isCurrent:()=>boolean}>;
type Point=readonly [number,number,number];
export type PositiveTextureOwner=Readonly<{itemId:bigint;textureMapId:bigint;textureId:bigint;isCurrent:()=>boolean}>;
type Texel=readonly [number,number];
type PositivePixels=Readonly<{width:number;height:number;rgba:readonly number[];corners:readonly Texel[]}>;
const owners=new WeakMap<PositiveTextureOwner,Readonly<{mesh:IfcTypePreviewMesh;pixels:PositivePixels}>>();

/** 🎨 Returns immutable source pixels and ordered corner UVs for the live witness. */
export function positiveTexturePixels(owner:PositiveTextureOwner,mesh:IfcTypePreviewMesh):PositivePixels|undefined{
 return ownsPositiveTexture(owner,mesh,owner.textureMapId,owner.textureId)?owners.get(owner)?.pixels:undefined;
}

/** 🔒 Checks that the current witness was issued for this exact mesh and texture map. */
export function ownsPositiveTexture(owner:PositiveTextureOwner,mesh:IfcTypePreviewMesh,map:bigint,texture:bigint):boolean{
 return owners.get(owner)?.mesh===mesh&&owner.textureMapId===map&&owner.textureId===texture&&owner.isCurrent();
}
function declaration(entity:IfcEntity|undefined,name:string):entity is IfcEntity{
 if(!entity)return false;
 try{ifcGeometryEntity(entity,[name]);return true;}catch{return false;}
}
const mentions=(value:IfcEntity["args"][number]|undefined,id:bigint)=>
 value?.kind==="aggregate"?value.value.filter(entry=>entry.kind==="reference"&&entry.value===id).length:0;
const equal=(a:ArrayLike<number>,b:readonly number[])=>a.length===b.length&&b.every((value,i)=>value===a[i]);

async function exactZeroOrigin(source:string,id:bigint,control:IfcIoControl):Promise<boolean>{
 const reader=new IfcStepReader(await prepareIfcStepSource(source,control),control);
 await reader.take("ISO-10303-21");await reader.take(";");await reader.take("HEADER");await reader.take(";");
 for(const header of ["FILE_DESCRIPTION","FILE_NAME","FILE_SCHEMA"]){
  if(await reader.word()!==header)return false;
  await reader.args();await reader.take(";");
 }
 await reader.take("ENDSEC");await reader.take(";");await reader.take("DATA");await reader.take(";");
 while(!await reader.is("ENDSEC")){
  const record=await reader.id();await reader.take("=");
  if(record!==id){await reader.skipStatementTail("positive-map-origin");continue;}
  if(await reader.word()!=="IFCCARTESIANPOINT")return false;
  await reader.take("(");await reader.take("(");
  for(let i=0;i<3;i++){
   if(i)await reader.take(",");
   await reader.skip();const from=reader.at;
   const value=await reader.value(0);
   if(value.kind!=="real"||reader.at-from>64||!/^[-+]?0+\.0*(?:[Ee][-+]?[0-9]+)?$/u.test(reader.text.slice(from,reader.at)))return false;
  }
  await reader.take(")");await reader.take(")");await reader.take(";");
  return true;
 }
 return false;
}

/** 🌓 Issues a face-winding witness for the selected, unedited authoring source and mesh. */
export async function provePositiveTypeTexture(source:string,mesh:IfcTypePreviewMesh,guard:Guard):Promise<PositiveTextureOwner|undefined>{
 let active=true;
 const current=()=>{
  if(!active)return false;
  try {active=!guard.signal.aborted&&guard.isCurrent()===true;} catch {active=false;}
  return active;
 };
 const signal=guard.signal,{entityId:itemId,typeId,mapId}=mesh;
 if(!current()||!source||source.length>64*1024||mesh.positions.length>128||mesh.indices.length>768)return;
 const inputs={
  positions:mesh.positions.map(point=>Object.freeze([...point]) as Point),
  indices:Object.freeze([...mesh.indices]),
  mappingOrigin:Object.freeze([...mesh.mappingOrigin]),
 };
 const unchanged=()=>mesh.entityId===itemId&&mesh.typeId===typeId&&mesh.mapId===mapId&&
   equal(mesh.mappingOrigin,inputs.mappingOrigin)&&equal(mesh.indices,inputs.indices)&&
   mesh.positions.length===inputs.positions.length&&inputs.positions.every((point,i)=>!!mesh.positions[i]&&equal(mesh.positions[i]!,point));
 const fence=()=>current()&&unchanged();
 const control={signal,batchSize:32,maxEntities:4096,maxValues:1_000_000};
 const snapshot=await parseIfc4x3Step(source,control);
 if(!fence())return;
 const graph=(await IfcGeometryGraph.capture(snapshot,control)).artifact;
 if(!graph||!fence())return;
 const field=async(entity:IfcEntity,owner:string,name:string)=>{
  try{return await runIfcIoSteps(ifcGeometryFieldSteps(graph,entity,owner,name),control,"positive-texture-source");}
  catch(error){if(!(error instanceof IfcStepError)||error.code==="io.cancelled")throw error;}
 };
 const map=graph.lookup(mapId);
 if(!declaration(map,"IFCREPRESENTATIONMAP"))return;
 const axisRef=await field(map,"IFCREPRESENTATIONMAP","MappingOrigin");
 const axis=axisRef?.kind==="reference"?graph.lookup(axisRef.value):undefined;
 if(!declaration(axis,"IFCAXIS2PLACEMENT3D")||axis.args[1]?.kind!=="unset"||axis.args[2]?.kind!=="unset")return;
 const location=await field(axis,"IFCPLACEMENT","Location");
 if(location?.kind!=="reference"||!await exactZeroOrigin(source,location.value,control)||!fence())return;
 const repRef=await field(map,"IFCREPRESENTATIONMAP","MappedRepresentation");
 const representation=repRef?.kind==="reference"?graph.lookup(repRef.value):undefined;
 if(!declaration(representation,"IFCSHAPEREPRESENTATION")||
    mentions(await field(representation,"IFCREPRESENTATION","Items"),itemId)!==1)return;
 let directOwners=0;
 for(const [index,entry] of graph.snapshot.entities.entries()){
  if(index%32===0){await ifcCheckpoint(control,"positive-type-owner",index,graph.snapshot.entities.length);if(!fence())return;}
  if(entry.id!==representation.id&&ifcIsSubtype(entry.name,"IFCREPRESENTATION")&&mentions(entry.args[3],itemId))return;
  if(entry.id!==mapId&&entry.name==="IFCREPRESENTATIONMAP"&&entry.args[1]?.kind==="reference"&&
     entry.args[1].value===representation.id)return;
  if(!ifcIsSubtype(entry.name,"IFCTYPEPRODUCT"))continue;
  if(!declaration(entry,entry.name))return;
  const maps=await field(entry,"IFCTYPEPRODUCT","RepresentationMaps");
  if(!maps)return;
  const count=mentions(maps,mapId);
  if(count&&(entry.id!==typeId||count!==1))return;
  directOwners+=count;
 }
 if(directOwners!==1||!fence())return;
 const styles=graph.styledItemsFor(itemId),binding=styles.next().value;
 if(!declaration(binding,"IFCSTYLEDITEM"))return;
 const boundItem=await field(binding,"IFCSTYLEDITEM","Item");
 if(boundItem?.kind!=="reference"||boundItem.value!==itemId)return;
 const styleRefs=await field(binding,"IFCSTYLEDITEM","Styles");
 const styleRef=styleRefs?.kind==="aggregate"&&styleRefs.value.length===1?styleRefs.value[0]:undefined;
 if(styleRef?.kind!=="reference"||!styles.next().done)return;
 const style=graph.lookup(styleRef.value);
 if(!declaration(style,"IFCSURFACESTYLE"))return;
 const side=await field(style,"IFCSURFACESTYLE","Side"),parts=await field(style,"IFCSURFACESTYLE","Styles");
 if(side?.kind!=="enum"||side.value!=="POSITIVE"||parts?.kind!=="aggregate")return;
 const textureParts=parts.value.flatMap(value=>{
  const declaration=value.kind==="reference"?graph.lookup(value.value):undefined;
  return declaration?.name==="IFCSURFACESTYLEWITHTEXTURES"?[declaration]:[];
 });
 const refs=textureParts.length===1&&declaration(textureParts[0],"IFCSURFACESTYLEWITHTEXTURES")?
  await field(textureParts[0],"IFCSURFACESTYLEWITHTEXTURES","Textures"):undefined;
 const textureRef=refs?.kind==="aggregate"&&refs.value.length===1?refs.value[0]:undefined;
 const texture=textureRef?.kind==="reference"?graph.lookup(textureRef.value):undefined;
 if(!declaration(texture,"IFCPIXELTEXTURE"))return;
 const maps=graph.textureMapsFor(itemId),textureMap=maps.next().value;
 const mapRefs=textureMap?.args[0],mapRef=mapRefs?.kind==="aggregate"&&mapRefs.value.length===1?mapRefs.value[0]:undefined;
 if(!declaration(textureMap,"IFCINDEXEDTRIANGLETEXTUREMAP")||mapRef?.kind!=="reference"||mapRef.value!==texture.id||!maps.next().done)return;

 const represented=(await previewIfc4x3Type(snapshot,typeId,control)).artifact?.filter(row=>row.mapId===mapId&&row.entityId===itemId);
 const expected=represented?.length===1?represented[0]:undefined;
 if(!expected||!fence()||!equal(expected.mappingOrigin,ifcIdentity())||!equal(expected.mappingOrigin,inputs.mappingOrigin)||
   !equal(expected.indices,inputs.indices)||
   expected.positions.length!==inputs.positions.length||!inputs.positions.every((point,i)=>equal(expected.positions[i]!,point)))return;
 const faces=graph.lookup(itemId);
 if(!declaration(faces,"IFCTRIANGULATEDFACESET"))return;
 const closed=await field(faces,"IFCTRIANGULATEDFACESET","Closed");
 if(closed?.kind!=="enum")return;
 if(closed.value==="F"){
  if(!(await certifyIfcOpenWinding(source,itemId,mesh,{signal})).admitted||!fence())return;
 }else{
  if(closed.value!=="T"||!(await certifyIfcConvexOutward(source,itemId,{signal})).admitted||!fence())return;
  const triangles=Array.from({length:inputs.indices.length/3},(_,i)=>inputs.indices.slice(3*i,3*i+3));
  if(inputs.indices.length%3!==0||!(await certifyConvexOutward(inputs.positions,triangles,{signal})).admitted||!fence())return;
 }
 const uv=(await decodeIfc4x3IndexedTextureMapFromGraph(graph,textureMap.id,control)).artifact;
 if(!uv||!fence()||uv.targetId!==itemId||uv.textureId!==texture.id||uv.transformId!==undefined||
    uv.indices.length!==inputs.indices.length||!equal(uv.positionIndices,inputs.indices))return;
 const image=(await decodeIfc4x3PixelTextureFromGraph(graph,texture.id,control)).artifact;
 if(!image||!fence()||image.textureId!==texture.id||image.transformId!==undefined||image.rgba.some((byte,i)=>i%4===3&&byte!==255))return;
 const corners=uv.indices.map(index=>uv.coordinates[index]);
 if(!corners.every(value=>value?.every(axis=>Number.isFinite(axis)&&axis>=0&&axis<=1)))return;
 const pixels=Object.freeze({width:image.width,height:image.height,rgba:Object.freeze(Array.from(image.rgba)),
  corners:Object.freeze(corners.map(value=>Object.freeze([...value!] as [number,number])))});
 const owner=Object.freeze({itemId,textureMapId:textureMap.id,textureId:texture.id,isCurrent:()=>{
  if(!fence())active=false;
  return active;
 }});
 owners.set(owner,{mesh,pixels});
 return owner;
}
