/** 🧱 Duplicate one independently editable IFC4.3 wall through a sparse transaction. */
import type { IfcEntity,IfcSnapshot,IfcValue } from "../🧬️schema/📸️snapshot/🟦️.ts";
import type { IfcDiff } from "../🧬️schema/🔺️diff/🟦️.ts";
import { ifcIsSubtype } from "../🧬️schema/📚️catalog/🟦️.ts";
import { ifcCheckpoint,runIfcIoSteps,type IfcIoControl } from "../🚪️io/control.ts";
import { IfcGeometryGraph,ifcMultiply,ifcIdentity,ifcNormalizeDirection } from "../🚪️io/geometry.ts";
import { captureIfcGeometryControl } from "../🚪️io/geometry/control.ts";
import { ifcRectangleExtrusionSteps } from "../🚪️io/geometry/rectangle.ts";
import { ifcIProfileExtrusionSteps } from "../🚪️io/geometry/i-profile.ts";
import { ifcCircleExtrusionSteps } from "../🚪️io/geometry/circle.ts";
import { ifcRoundedRectangleExtrusionSteps } from "../🚪️io/geometry/rounded.ts";
import { ifcPolylineExtrusionSteps } from "../🚪️io/geometry/polyline.ts";
import { ifcReal } from "../🚪️io/step.ts";
import { declaredField,entityValues } from "./model-fields.ts";
import { inspectLocalPlacement } from "./local-placement.ts";
import { inspectExtrusionDepth, validRectangularExtrusionPreview, type ExtrusionDepth } from "./extrusion.ts";

export interface Ifc4x3WallDuplication {wallId:bigint;guid:string;offset:{x:number;y:number}}
const maxId=18446744073709551615n;
const guidShape=/^[0-3][0-9A-Za-z_$]{21}$/;
const plain=(value:unknown,keys:readonly string[]):boolean=>value!==null&&typeof value==="object"&&Object.getPrototypeOf(value)===Object.prototype&&Reflect.ownKeys(value).length===keys.length&&keys.every(key=>{const descriptor=Object.getOwnPropertyDescriptor(value,key);return !!descriptor&&"value" in descriptor;});
const reference=(id:bigint):IfcValue=>({kind:"reference",value:id});
const refId=(value:IfcValue|undefined)=>value?.kind==="reference"?value.value:undefined;
const single=(value:IfcValue|undefined)=>value?.kind==="aggregate"&&value.value.length===1?refId(value.value[0]):undefined;

/** 🧬 Copy the editable geometry chain and extend exactly one spatial containment atomically. */
export async function duplicateIfc4x3WallDiff(snapshot:IfcSnapshot,input:Ifc4x3WallDuplication,source:IfcIoControl={}):Promise<IfcDiff>{
 return duplicateIfc4x3PrismDiff(snapshot,input,"IFCWALL",source);
}
export async function duplicateIfc4x3BeamDiff(snapshot:IfcSnapshot,input:{beamId:bigint;guid:string;materialGuid?:string;offset:{x:number;y:number}},source:IfcIoControl={}):Promise<IfcDiff>{
 if(!plain(input,["beamId","guid","offset"])&&!plain(input,["beamId","guid","materialGuid","offset"]))throw Error("duplicate.input");
 const materialGuid=input.materialGuid;if(materialGuid!==undefined&&(typeof materialGuid!=="string"||!guidShape.test(materialGuid)||materialGuid===input.guid))throw Error("duplicate.guid");
 return duplicateIfc4x3PrismDiff(snapshot,{wallId:input.beamId,guid:input.guid,offset:input.offset},"IFCBEAM",source,materialGuid);
}
export async function duplicateIfc4x3ColumnDiff(snapshot:IfcSnapshot,input:{columnId:bigint;guid:string;materialGuid?:string;offset:{x:number;y:number}},source:IfcIoControl={}):Promise<IfcDiff>{
 if(!plain(input,["columnId","guid","offset"])&&!plain(input,["columnId","guid","materialGuid","offset"]))throw Error("duplicate.input");
 const materialGuid=input.materialGuid;if(materialGuid!==undefined&&(typeof materialGuid!=="string"||!guidShape.test(materialGuid)||materialGuid===input.guid))throw Error("duplicate.guid");
 return duplicateIfc4x3PrismDiff(snapshot,{wallId:input.columnId,guid:input.guid,offset:input.offset},"IFCCOLUMN",source,materialGuid);
}
export async function duplicateIfc4x3SlabDiff(snapshot:IfcSnapshot,input:{slabId:bigint;guid:string;offset:{x:number;y:number}},source:IfcIoControl={}):Promise<IfcDiff>{
 if(!plain(input,["slabId","guid","offset"]))throw Error("duplicate.input");
 return duplicateIfc4x3PrismDiff(snapshot,{wallId:input.slabId,guid:input.guid,offset:input.offset},"IFCSLAB",source);
}
async function duplicateIfc4x3PrismDiff(snapshot:IfcSnapshot,input:Ifc4x3WallDuplication,kind:"IFCWALL"|"IFCBEAM"|"IFCCOLUMN"|"IFCSLAB",source:IfcIoControl,materialGuid?:string):Promise<IfcDiff>{const result=await prepareIfc4x3Prism(snapshot,input,kind,source,materialGuid,false);if(!result.diff)throw Error("duplicate.representation");return result.diff;}
export async function inspectIfc4x3SlabDimensions(snapshot:IfcSnapshot,slabId:bigint,source:IfcIoControl={}):Promise<ExtrusionDepth>{const result=await prepareIfc4x3Prism(snapshot,{wallId:slabId,guid:"0000000000000000000000",offset:{x:0,y:0}},"IFCSLAB",source,undefined,true);if(!result.extrusion)throw Error("slab.dimensions-unavailable");return result.extrusion;}
export async function inspectIfc4x3WallDimensions(snapshot:IfcSnapshot,wallId:bigint,source:IfcIoControl={}):Promise<ExtrusionDepth>{const result=await prepareIfc4x3Prism(snapshot,{wallId,guid:"0000000000000000000000",offset:{x:0,y:0}},"IFCWALL",source,undefined,true);if(!result.extrusion)throw Error("wall.dimensions-unavailable");return result.extrusion;}
async function prepareIfc4x3Prism(snapshot:IfcSnapshot,input:Ifc4x3WallDuplication,kind:"IFCWALL"|"IFCBEAM"|"IFCCOLUMN"|"IFCSLAB",source:IfcIoControl,materialGuid:string|undefined,admissionOnly:boolean):Promise<{diff?:IfcDiff;extrusion?:ExtrusionDepth}>{
 if(!plain(input,["wallId","guid","offset"])||typeof input.wallId!=="bigint"||input.wallId<1n||typeof input.guid!=="string"||!guidShape.test(input.guid)||!plain(input.offset,["x","y"])||!Number.isFinite(input.offset.x)||!Number.isFinite(input.offset.y))throw Error("duplicate.input");
 const wallId=input.wallId,guid=input.guid,offset={...input.offset},control=captureIfcGeometryControl(source);
 const admitted=await IfcGeometryGraph.capture(snapshot,control),graph=admitted.artifact;
 if(!graph)throw Error("duplicate.graph");
 const wall=graph.lookup(wallId);
 if(!wall||wall.name!==kind||wall.complex?.length)throw Error("duplicate.wall");
 const sourceGuid=declaredField(wall,"GLOBALID").value;if((kind==="IFCSLAB"||kind==="IFCWALL"&&admissionOnly)&&(sourceGuid?.kind!=="string"||!guidShape.test(sourceGuid.value)))throw Error("duplicate.guid");
 const location=await inspectLocalPlacement(graph.snapshot,wallId,control);
 if(!location)throw Error("duplicate.placement");
 const local=graph.lookup(refId(declaredField(wall,"OBJECTPLACEMENT").value)??0n);
 const relative=local&&declaredField(local,"RELATIVEPLACEMENT"),axis=relative&&graph.lookup(refId(relative.value)??0n);
 const point=graph.lookup(location.point),shape=graph.lookup(refId(declaredField(wall,"REPRESENTATION").value)??0n);
 const representation=shape&&graph.lookup(single(declaredField(shape,"REPRESENTATIONS").value)??0n);
 const item=representation&&graph.lookup(single(declaredField(representation,"ITEMS").value)??0n);
 if(!local||!relative||!axis||!point||!shape||!representation||!item||representation.name!=="IFCSHAPEREPRESENTATION")throw Error("duplicate.representation");
 const identifier=declaredField(representation,"REPRESENTATIONIDENTIFIER").value,type=declaredField(representation,"REPRESENTATIONTYPE").value;
 const extrusion=await inspectExtrusionDepth(graph.snapshot,wallId,item.id,control,kind==="IFCBEAM",kind==="IFCSLAB",kind==="IFCWALL"&&admissionOnly);
 if(identifier?.kind!=="string"||identifier.value.toUpperCase()!=="BODY"||type?.kind!=="string"||type.value.toUpperCase()!=="SWEPTSOLID"||!extrusion||((kind==="IFCCOLUMN"||kind==="IFCSLAB"||kind==="IFCWALL"&&admissionOnly)&&!extrusion.section))throw Error("duplicate.representation");
 const context=graph.ref(declaredField(representation,"CONTEXTOFITEMS").value);
 const parent=context.name==="IFCGEOMETRICREPRESENTATIONSUBCONTEXT"?graph.ref(declaredField(context,"PARENTCONTEXT").value):context;
 if(parent.name!=="IFCGEOMETRICREPRESENTATIONCONTEXT")throw Error("duplicate.context");
 const frame=ifcMultiply(graph.axis(declaredField(parent,"WORLDCOORDINATESYSTEM").value),await graph.placementAsync(declaredField(wall,"OBJECTPLACEMENT").value,control));
 const profile=graph.ref(declaredField(item,"SWEPTAREA").value),scale=await graph.lengthScaleAsync(control),maximum=control.maxValues!;
 if(kind!=="IFCWALL"&&profile.name!=="IFCRECTANGLEPROFILEDEF")throw Error("duplicate.representation");
 const steps=profile.name==="IFCISHAPEPROFILEDEF"?ifcIProfileExtrusionSteps(graph,item,frame,scale,control.curveSampling,maximum):profile.name==="IFCRECTANGLEPROFILEDEF"?ifcRectangleExtrusionSteps(graph,item,frame,scale,maximum):profile.name==="IFCCIRCLEPROFILEDEF"?ifcCircleExtrusionSteps(graph,item,frame,scale,control.curveSampling,maximum):profile.name==="IFCROUNDEDRECTANGLEPROFILEDEF"?ifcRoundedRectangleExtrusionSteps(graph,item,frame,scale,control.curveSampling,maximum):ifcPolylineExtrusionSteps(graph,item,frame,scale,control.curveSampling,maximum);
 const mesh=await runIfcIoSteps(steps,control,"duplicate-profile");
 if((kind==="IFCSLAB"||kind==="IFCWALL")&&admissionOnly){const position=declaredField(item,"POSITION").value;if(!position)throw Error(kind==="IFCWALL"?"wall.dimensions-unavailable":"slab.dimensions-unavailable");const directionValue=declaredField(item,"EXTRUDEDDIRECTION").value;if(!directionValue)throw Error(kind==="IFCWALL"?"wall.dimensions-unavailable":"slab.dimensions-unavailable");const solidFrame=ifcMultiply(frame,position.kind==="unset"?ifcIdentity():graph.axis(position)),direction=graph.vector(directionValue),normalized=ifcNormalizeDirection(direction);if(!solidFrame.every(Number.isFinite)||solidFrame[2]!==0||solidFrame[6]!==0||solidFrame[8]!==0||solidFrame[9]!==0||solidFrame[10]===0||normalized[0]!==0||normalized[1]!==0||Math.abs(direction[2])<1e-100||Math.abs(direction[2])>1e100)throw Error(kind==="IFCWALL"?"wall.dimensions-unavailable":"slab.dimensions-unavailable");if(kind==="IFCWALL"){const profilePosition=declaredField(profile,"POSITION").value;if(!profilePosition)throw Error("wall.dimensions-unavailable");const inner=ifcMultiply(position.kind==="unset"?ifcIdentity():graph.axis(position),profilePosition.kind==="unset"?ifcIdentity():graph.axis(profilePosition));if(!inner.every(Number.isFinite)||inner[1]!==0||inner[4]!==0||inner[0]===0||inner[5]===0)throw Error("wall.dimensions-unavailable");}if(!validRectangularExtrusionPreview(mesh))throw Error(kind==="IFCWALL"?"wall.dimensions-unavailable":"slab.dimensions-unavailable");const [a,b,,d,e]=mesh.positions;if(!a||!b||!d||!e||b[2]!==a[2]||d[2]!==a[2]||e[0]!==a[0]||e[1]!==a[1]||e[2]===a[2])throw Error(kind==="IFCWALL"?"wall.dimensions-unavailable":"slab.dimensions-unavailable");}
 const coordinates=[location.coordinates[0]+offset.x,location.coordinates[1]+offset.y,location.coordinates[2]];
 if(coordinates.some(value=>!Number.isFinite(value)) || kind!=="IFCWALL" && (offset.x!==0 && coordinates[0]===location.coordinates[0] || offset.y!==0 && coordinates[1]===location.coordinates[1]))throw Error("duplicate.offset");
 let containment:IfcEntity|undefined,materialRelation:IfcEntity|undefined,maxIdSeen=0n,scanned=0;
 for(const row of graph.snapshot.entities){
  if(row.id>maxIdSeen)maxIdSeen=row.id;
  if((kind==="IFCCOLUMN" || kind==="IFCSLAB" || kind==="IFCWALL"&&admissionOnly || kind==="IFCBEAM" && !!extrusion.materialAssignment) && row.complex?.length && (ifcIsSubtype(row.name,"IFCROOT") || row.complex.some(part=>ifcIsSubtype(part.name,"IFCROOT"))))throw Error("duplicate.guid");
  if(ifcIsSubtype(row.name,"IFCROOT")){
   const existing=declaredField(row,"GLOBALID").value;
   if((kind==="IFCSLAB"||kind==="IFCWALL"&&admissionOnly)&&row.id!==wallId&&existing?.kind==="string"&&sourceGuid?.kind==="string"&&existing.value===sourceGuid.value)throw Error("duplicate.guid");
   if(existing?.kind==="string"&&((!admissionOnly&&existing.value===guid)||((kind==="IFCCOLUMN" || kind==="IFCBEAM" && !!extrusion.materialAssignment)&&existing.value===materialGuid)))throw Error("duplicate.guid");
  }
  let occurrences=0;
  for(const value of entityValues(row)){
   if(++scanned%1024===0)await ifcCheckpoint(control,"duplicate-references",scanned,0);
   if(value.kind==="reference"&&value.value===wallId)occurrences++;
  }
  if(!occurrences)continue;
  if((kind==="IFCCOLUMN"||kind==="IFCBEAM")&&extrusion.materialAssignment?.relation===row.id){if(occurrences!==1||materialRelation||!materialGuid||row.name!=="IFCRELASSOCIATESMATERIAL"||row.complex?.length)throw Error("duplicate.association");materialRelation=row;continue;}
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
 if(!containment||maxIdSeen+7n>maxId||(extrusion.materialAssignment&&!materialRelation))throw Error("duplicate.containment");
 if(kind==="IFCSLAB"||kind==="IFCWALL"&&admissionOnly)for(const args of [graph.snapshot.header.fileDescription,graph.snapshot.header.fileName,graph.snapshot.header.fileSchema])for(const value of entityValues({id:0n,name:"",args,complex:[]})){if(++scanned%1024===0)await ifcCheckpoint(control,"duplicate-references",scanned,0);if(value.kind==="reference"&&(value.value===wallId||value.value===containment.id))throw Error("duplicate.association");}
 if(admissionOnly)return {extrusion};
 const added:NonNullable<NonNullable<IfcDiff["entities"]>["added"]>=[];
 const clone=(original:IfcEntity,changes:Record<string,IfcValue>):bigint=>{
  if(maxIdSeen===maxId)throw Error("duplicate.containment");
  const copied=structuredClone(original),id=++maxIdSeen;
  for(const [name,value] of Object.entries(changes)){
   const field=declaredField(copied,name);if(field.index<0)throw Error("duplicate.declaration");
   copied.args[field.index]=value;
  }
  copied.id=id;added.push({index:graph.snapshot.entities.length+added.length,entity:copied});return id;
 };
 const copyReference=(value:IfcValue|undefined,name:string):IfcValue=>{
  const row=graph.lookup(refId(value)??0n);
  if(!row||row.name!==name||row.complex?.length)throw Error("duplicate.representation");
  return reference(clone(row,{}));
 };
 const copyAxis=(original:IfcEntity,expected:"IFCAXIS2PLACEMENT2D"|"IFCAXIS2PLACEMENT3D"):bigint=>{
  if(original.name!==expected||original.complex?.length)throw Error("duplicate.representation");
  const changes:Record<string,IfcValue>={LOCATION:copyReference(declaredField(original,"LOCATION").value,"IFCCARTESIANPOINT")};
  for(const field of original.name==="IFCAXIS2PLACEMENT3D"?["AXIS","REFDIRECTION"]:["REFDIRECTION"]){
   const value=declaredField(original,field).value;
   if(value?.kind!=="unset")changes[field]=copyReference(value,"IFCDIRECTION");
  }
  return clone(original,changes);
 };
 const nextPoint=clone(point,{COORDINATES:{kind:"aggregate",value:coordinates.map(ifcReal)}});
 const axisChanges:Record<string,IfcValue>={LOCATION:reference(nextPoint)};
 if(kind!=="IFCWALL")for(const field of ["AXIS","REFDIRECTION"]){const value=declaredField(axis,field).value;if(value?.kind!=="unset")axisChanges[field]=copyReference(value,"IFCDIRECTION");}
 const nextAxis=clone(axis,axisChanges);
 const nextLocal=clone(local,{RELATIVEPLACEMENT:reference(nextAxis)});
 const itemChanges:Record<string,IfcValue>={};
 if(kind!=="IFCWALL"){
  const position=declaredField(profile,"POSITION").value,profileChanges:Record<string,IfcValue>={};
  if(position?.kind!=="unset"){const profileAxis=graph.lookup(refId(position)??0n);if(!profileAxis)throw Error("duplicate.representation");profileChanges.POSITION=reference(copyAxis(profileAxis,"IFCAXIS2PLACEMENT2D"));}
  itemChanges.SWEPTAREA=reference(clone(profile,profileChanges));
  itemChanges.EXTRUDEDDIRECTION=copyReference(declaredField(item,"EXTRUDEDDIRECTION").value,"IFCDIRECTION");
  const solidPosition=declaredField(item,"POSITION").value;
  if(solidPosition?.kind!=="unset"){const solidAxis=graph.lookup(refId(solidPosition)??0n);if(!solidAxis)throw Error("duplicate.representation");itemChanges.POSITION=reference(copyAxis(solidAxis,"IFCAXIS2PLACEMENT3D"));}
 }
 const nextItem=clone(item,itemChanges);
 const nextRepresentation=clone(representation,{ITEMS:{kind:"aggregate",value:[reference(nextItem)]}});
 const nextShape=clone(shape,{REPRESENTATIONS:{kind:"aggregate",value:[reference(nextRepresentation)]}});
 const nextWall=clone(wall,{GLOBALID:{kind:"string",value:guid},OBJECTPLACEMENT:reference(nextLocal),REPRESENTATION:reference(nextShape)});
 if(materialRelation){clone(materialRelation,{GLOBALID:{kind:"string",value:materialGuid!},OWNERHISTORY:{kind:"unset"},NAME:{kind:"unset"},DESCRIPTION:{kind:"unset"},RELATEDOBJECTS:{kind:"aggregate",value:[reference(nextWall)]},RELATINGMATERIAL:reference(extrusion.materialAssignment!.material)});}
 const field=declaredField(containment,"RELATEDELEMENTS");
 if(field.value?.kind!=="aggregate")throw Error("duplicate.containment");
 const values:IfcValue[]=[];
 for(const value of field.value.value){if(++scanned%1024===0)await ifcCheckpoint(control,"duplicate-containment",scanned,0);values.push(value);}
 values.push(reference(nextWall));
 await ifcCheckpoint(control,"duplicate-complete",scanned,scanned);
 return{diff:{entities:{added,modified:[{id:containment.id,diff:{args:{modified:[{index:field.index,value:{kind:"aggregate",value:values}}]}}}]}}};
}
