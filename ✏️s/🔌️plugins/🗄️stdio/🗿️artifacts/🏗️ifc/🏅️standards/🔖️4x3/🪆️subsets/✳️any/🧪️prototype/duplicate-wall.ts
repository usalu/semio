/** 🧱 Duplicate one independently editable IFC4.3 wall through a sparse transaction. */
import type { IfcEntity,IfcSnapshot,IfcValue } from "../🧬️schema/📸️snapshot/🟦️.ts";
import type { IfcDiff } from "../🧬️schema/🔺️diff/🟦️.ts";
import { ifcIsSubtype } from "../🧬️schema/📚️catalog/🟦️.ts";
import { ifcCheckpoint,runIfcIoSteps,type IfcIoControl } from "../🚪️io/control.ts";
import { IfcGeometryGraph,ifcMultiply } from "../🚪️io/geometry.ts";
import { captureIfcGeometryControl } from "../🚪️io/geometry/control.ts";
import { ifcRectangleExtrusionSteps } from "../🚪️io/geometry/rectangle.ts";
import { ifcIProfileExtrusionSteps } from "../🚪️io/geometry/i-profile.ts";
import { ifcCircleExtrusionSteps } from "../🚪️io/geometry/circle.ts";
import { ifcRoundedRectangleExtrusionSteps } from "../🚪️io/geometry/rounded.ts";
import { ifcPolylineExtrusionSteps } from "../🚪️io/geometry/polyline.ts";
import { ifcReal } from "../🚪️io/step.ts";
import { declaredField,entityValues } from "./model-fields.ts";
import { inspectLocalPlacement } from "./local-placement.ts";
import { inspectExtrusionDepth } from "./extrusion.ts";

export interface Ifc4x3WallDuplication {wallId:bigint;guid:string;offset:{x:number;y:number}}
const maxId=18446744073709551615n;
const guidShape=/^[0-3][0-9A-Za-z_$]{21}$/;
const plain=(value:unknown,keys:readonly string[]):boolean=>value!==null&&typeof value==="object"&&Object.getPrototypeOf(value)===Object.prototype&&Reflect.ownKeys(value).length===keys.length&&keys.every(key=>{const descriptor=Object.getOwnPropertyDescriptor(value,key);return !!descriptor&&"value" in descriptor;});
const reference=(id:bigint):IfcValue=>({kind:"reference",value:id});
const refId=(value:IfcValue|undefined)=>value?.kind==="reference"?value.value:undefined;
const single=(value:IfcValue|undefined)=>value?.kind==="aggregate"&&value.value.length===1?refId(value.value[0]):undefined;

/** 🧬 Copy the editable geometry chain and extend exactly one spatial containment atomically. */
export async function duplicateIfc4x3WallDiff(snapshot:IfcSnapshot,input:Ifc4x3WallDuplication,source:IfcIoControl={}):Promise<IfcDiff>{
 if(!plain(input,["wallId","guid","offset"])||typeof input.wallId!=="bigint"||input.wallId<1n||typeof input.guid!=="string"||!guidShape.test(input.guid)||!plain(input.offset,["x","y"])||!Number.isFinite(input.offset.x)||!Number.isFinite(input.offset.y))throw Error("duplicate.input");
 const wallId=input.wallId,guid=input.guid,offset={...input.offset},control=captureIfcGeometryControl(source);
 const admitted=await IfcGeometryGraph.capture(snapshot,control),graph=admitted.artifact;
 if(!graph)throw Error("duplicate.graph");
 const wall=graph.lookup(wallId);
 if(!wall||wall.name!=="IFCWALL"||wall.complex?.length)throw Error("duplicate.wall");
 const location=await inspectLocalPlacement(graph.snapshot,wallId,control);
 if(!location)throw Error("duplicate.placement");
 const local=graph.lookup(refId(declaredField(wall,"OBJECTPLACEMENT").value)??0n);
 const relative=local&&declaredField(local,"RELATIVEPLACEMENT"),axis=relative&&graph.lookup(refId(relative.value)??0n);
 const point=graph.lookup(location.point),shape=graph.lookup(refId(declaredField(wall,"REPRESENTATION").value)??0n);
 const representation=shape&&graph.lookup(single(declaredField(shape,"REPRESENTATIONS").value)??0n);
 const item=representation&&graph.lookup(single(declaredField(representation,"ITEMS").value)??0n);
 if(!local||!relative||!axis||!point||!shape||!representation||!item||representation.name!=="IFCSHAPEREPRESENTATION")throw Error("duplicate.representation");
 const identifier=declaredField(representation,"REPRESENTATIONIDENTIFIER").value,type=declaredField(representation,"REPRESENTATIONTYPE").value;
 if(identifier?.kind!=="string"||identifier.value.toUpperCase()!=="BODY"||type?.kind!=="string"||type.value.toUpperCase()!=="SWEPTSOLID"||!await inspectExtrusionDepth(graph.snapshot,wallId,item.id,control))throw Error("duplicate.representation");
 const context=graph.ref(declaredField(representation,"CONTEXTOFITEMS").value);
 const parent=context.name==="IFCGEOMETRICREPRESENTATIONSUBCONTEXT"?graph.ref(declaredField(context,"PARENTCONTEXT").value):context;
 if(parent.name!=="IFCGEOMETRICREPRESENTATIONCONTEXT")throw Error("duplicate.context");
 const frame=ifcMultiply(graph.axis(declaredField(parent,"WORLDCOORDINATESYSTEM").value),await graph.placementAsync(declaredField(wall,"OBJECTPLACEMENT").value,control));
 const profile=graph.ref(declaredField(item,"SWEPTAREA").value),scale=await graph.lengthScaleAsync(control),maximum=control.maxValues!;
 const steps=profile.name==="IFCISHAPEPROFILEDEF"?ifcIProfileExtrusionSteps(graph,item,frame,scale,control.curveSampling,maximum):profile.name==="IFCRECTANGLEPROFILEDEF"?ifcRectangleExtrusionSteps(graph,item,frame,scale,maximum):profile.name==="IFCCIRCLEPROFILEDEF"?ifcCircleExtrusionSteps(graph,item,frame,scale,control.curveSampling,maximum):profile.name==="IFCROUNDEDRECTANGLEPROFILEDEF"?ifcRoundedRectangleExtrusionSteps(graph,item,frame,scale,control.curveSampling,maximum):ifcPolylineExtrusionSteps(graph,item,frame,scale,control.curveSampling,maximum);
 await runIfcIoSteps(steps,control,"duplicate-profile");
 const coordinates=[location.coordinates[0]+offset.x,location.coordinates[1]+offset.y,location.coordinates[2]];
 if(coordinates.some(value=>!Number.isFinite(value)))throw Error("duplicate.offset");
 let containment:IfcEntity|undefined,maxIdSeen=0n,scanned=0;
 for(const row of graph.snapshot.entities){
  if(row.id>maxIdSeen)maxIdSeen=row.id;
  if(ifcIsSubtype(row.name,"IFCROOT")){
   const existing=declaredField(row,"GLOBALID").value;
   if(existing?.kind==="string"&&existing.value===guid)throw Error("duplicate.guid");
  }
  let occurrences=0;
  for(const value of entityValues(row)){
   if(++scanned%1024===0)await ifcCheckpoint(control,"duplicate-references",scanned,0);
   if(value.kind==="reference"&&value.value===wallId)occurrences++;
  }
  if(!occurrences)continue;
  if(occurrences!==1||row.name!=="IFCRELCONTAINEDINSPATIALSTRUCTURE"||row.complex?.length||containment)throw Error("duplicate.association");
  const elements=declaredField(row,"RELATEDELEMENTS").value,structure=graph.lookup(refId(declaredField(row,"RELATINGSTRUCTURE").value)??0n);
  if(row.args.length!==6||elements?.kind!=="aggregate"||!structure||!ifcIsSubtype(structure.name,"IFCSPATIALELEMENT"))throw Error("duplicate.containment");
  let found=0;const members=new Set<bigint>();
  for(const value of elements.value){
   if(++scanned%1024===0)await ifcCheckpoint(control,"duplicate-containment",scanned,0);
   const member=value.kind==="reference"?graph.lookup(value.value):undefined;
   if(!member||!ifcIsSubtype(member.name,"IFCPRODUCT")||members.has(member.id))throw Error("duplicate.containment");
   members.add(member.id);if(member.id===wallId)found++;
  }
  if(found!==1)throw Error("duplicate.containment");
  containment=row;
 }
 if(!containment||maxIdSeen+7n>maxId)throw Error("duplicate.containment");
 const added:NonNullable<NonNullable<IfcDiff["entities"]>["added"]>=[];
 const clone=(original:IfcEntity,changes:Record<string,IfcValue>):bigint=>{
  const copied=structuredClone(original),id=++maxIdSeen;
  for(const [name,value] of Object.entries(changes)){
   const field=declaredField(copied,name);if(field.index<0)throw Error("duplicate.declaration");
   copied.args[field.index]=value;
  }
  copied.id=id;added.push({index:graph.snapshot.entities.length+added.length,entity:copied});return id;
 };
 const nextPoint=clone(point,{COORDINATES:{kind:"aggregate",value:coordinates.map(ifcReal)}});
 const nextAxis=clone(axis,{LOCATION:reference(nextPoint)});
 const nextLocal=clone(local,{RELATIVEPLACEMENT:reference(nextAxis)});
 const nextItem=clone(item,{});
 const nextRepresentation=clone(representation,{ITEMS:{kind:"aggregate",value:[reference(nextItem)]}});
 const nextShape=clone(shape,{REPRESENTATIONS:{kind:"aggregate",value:[reference(nextRepresentation)]}});
 const nextWall=clone(wall,{GLOBALID:{kind:"string",value:guid},OBJECTPLACEMENT:reference(nextLocal),REPRESENTATION:reference(nextShape)});
 const field=declaredField(containment,"RELATEDELEMENTS");
 if(field.value?.kind!=="aggregate")throw Error("duplicate.containment");
 const values:IfcValue[]=[];
 for(const value of field.value.value){if(++scanned%1024===0)await ifcCheckpoint(control,"duplicate-containment",scanned,0);values.push(value);}
 values.push(reference(nextWall));
 await ifcCheckpoint(control,"duplicate-complete",scanned,scanned);
 return{entities:{added,modified:[{id:containment.id,diff:{args:{modified:[{index:field.index,value:{kind:"aggregate",value:values}}]}}}]}};
}
