import type {IfcEntity,IfcSnapshot,IfcValue} from "../🧬️schema/📸️snapshot/🟦️.ts";
import {ifc4x3Catalog,ifcAttributeDeclarations} from "../🧬️schema/📚️catalog/🟦️.ts";
import {ifcNumber} from "../🚪️io/step.ts";
import {captureIfcIoControl,ifcCheckpoint,runIfcIoSteps,type IfcIoControl,type IfcIoSteps} from "../🚪️io/control.ts";
import {IfcGeometryGraph} from "../🚪️io/geometry.ts";
import {declaredField,entityValues} from "./model-fields.ts";
import {DEFAULT_LENGTH_UNIT_LIMITS,LengthUnitWork} from "../../../../../📐️geometry/📏️units/🟦️.ts";
import {Ifc4GeometryGraph} from "../../../../4️⃣4/🪆️subsets/✳️any/🧬️schema/📐️geometry/📖️reader/🟦️.ts";

export type SlabOpeningInspection = {host:bigint;opening:bigint;relation:bigint;placement:bigint;hostPlacement:bigint;placementKind:"independent"|"host-relative";predefinedType:string|null;profile:bigint;solid:bigint;depth:number} & ({shape:"circle";radius:number}|{shape:"rectangle";width:number;height:number});
const reference=(value?:IfcValue)=>value?.kind==="reference"?value.value:undefined;
/** 🔎 Read a uniquely owned slab void's declared shape, placement relation and metre dimensions. */
export async function inspectIfc4x3SlabOpening(snapshot:IfcSnapshot,input:{openingId:bigint;hostId?:bigint},source:IfcIoControl={}):Promise<SlabOpeningInspection>{
 if (!input || typeof input.openingId!=="bigint" || input.openingId<1n || (input.hostId!==undefined&&(typeof input.hostId!=="bigint"||input.hostId<1n))) throw Error("slab-opening.input");
 const {hostId:guard,openingId}=input,control=captureIfcIoControl(source),rows=new Map<bigint,IfcEntity>(),relations:IfcEntity[]=[];let project:IfcEntity|undefined,scanned=0,invalidUnitRoster=false;
 if(snapshot.entities.length>control.maxEntities!)throw Error("slab-opening.entity-limit");
 const due=()=>++scanned%512===0;
 await ifcCheckpoint(control,"slab-opening-inspect",0,snapshot.entities.length);
 const schemas=snapshot.header.fileSchema;if(schemas.length!==1||schemas[0]?.kind!=="aggregate"||schemas[0].value.length!==1||schemas[0].value[0]?.kind!=="string"||schemas[0].value[0].value!=="IFC4X3_ADD2")throw Error("slab-opening.schema");
 for(const row of snapshot.entities){if(due())await ifcCheckpoint(control,"slab-opening-inspect",scanned,0);if(typeof row.id!=="bigint"||row.id<1n||row.id>18_446_744_073_709_551_615n)invalidUnitRoster=true;if(rows.has(row.id))throw Error("slab-opening.identity");rows.set(row.id,row);if(row.name==="IFCPROJECT"){if(project)throw Error("slab-opening.project");project=row;}if(row.name==="IFCRELVOIDSELEMENT"&&reference(declaredField(row,"RELATEDOPENINGELEMENT").value)===openingId)relations.push(row);}
 const simple=(id:bigint|undefined,name:string)=>{const row=id===undefined?undefined:rows.get(id);if(!row||row.name!==name||row.complex?.length||row.args.length!==ifcAttributeDeclarations(name)?.length)throw Error("slab-opening.unsupported");return row;};
 if(!project||relations.length!==1)throw Error("slab-opening.relation");const relation=simple(relations[0]!.id,"IFCRELVOIDSELEMENT"),hostId=reference(declaredField(relation,"RELATINGBUILDINGELEMENT").value);if(hostId===undefined||(guard!==undefined&&guard!==hostId))throw Error("slab-opening.relation");const host=simple(hostId,"IFCSLAB"),opening=simple(openingId,"IFCOPENINGELEMENT");
 const hostPlacement=simple(reference(declaredField(host,"OBJECTPLACEMENT").value),"IFCLOCALPLACEMENT"),placement=simple(reference(declaredField(opening,"OBJECTPLACEMENT").value),"IFCLOCALPLACEMENT"),parent=declaredField(placement,"PLACEMENTRELTO").value;
 const placementKind=parent?.kind==="unset"?"independent":reference(parent)===hostPlacement.id?"host-relative":undefined;if(!placementKind)throw Error("slab-opening.placement");
 const valid=await runIfcIoSteps(IfcGeometryGraph.placementValiditySteps(snapshot,[{kind:"reference",value:hostPlacement.id},{kind:"reference",value:placement.id}]),control,"slab-opening-placement");if(!valid.every(Boolean))throw Error("slab-opening.placement");
 const shape=simple(reference(declaredField(opening,"REPRESENTATION").value),"IFCPRODUCTDEFINITIONSHAPE"),reps=declaredField(shape,"REPRESENTATIONS").value;if(reps?.kind!=="aggregate"||reps.value.length!==1)throw Error("slab-opening.shape");
 const body=simple(reference(reps.value[0]),"IFCSHAPEREPRESENTATION"),items=declaredField(body,"ITEMS").value,identifier=declaredField(body,"REPRESENTATIONIDENTIFIER").value,type=declaredField(body,"REPRESENTATIONTYPE").value;if(items?.kind!=="aggregate"||items.value.length!==1||identifier?.kind!=="string"||identifier.value!=="Body"||type?.kind!=="string"||type.value!=="SweptSolid")throw Error("slab-opening.shape");
 const solid=simple(reference(items.value[0]),"IFCEXTRUDEDAREASOLID"),profileId=reference(declaredField(solid,"SWEPTAREA").value),candidate=profileId===undefined?undefined:rows.get(profileId);if(!candidate||!["IFCCIRCLEPROFILEDEF","IFCRECTANGLEPROFILEDEF"].includes(candidate.name))throw Error("slab-opening.profile");const profile=simple(profileId,candidate.name),area=declaredField(profile,"PROFILETYPE").value;if(area?.kind!=="enum"||area.value!=="AREA")throw Error("slab-opening.profile");
 const expected=new Map([[shape.id,opening.id],[body.id,shape.id],[solid.id,body.id],[profile.id,solid.id]]),counts=new Map<bigint,number>();let voidReferences=0,values=0;
 for(const row of snapshot.entities)for(const value of entityValues(row)){if(++values>control.maxValues!)throw Error("slab-opening.value-limit");if(due())await ifcCheckpoint(control,"slab-opening-inspect",scanned,0);if(value.kind!=="reference")continue;if(row.name==="IFCRELVOIDSELEMENT"&&value.value===openingId){if(row.id!==relation.id||++voidReferences>1)throw Error("slab-opening.relation");}if(!expected.has(value.value))continue;if(expected.get(value.value)!==row.id)throw Error("slab-opening.shared");counts.set(value.value,(counts.get(value.value)??0)+1);}
 if(voidReferences!==1)throw Error("slab-opening.relation");
 for(const id of expected.keys())if(counts.get(id)!==1)throw Error("slab-opening.shared");
 const projectId=project.id;
 function* resolveUnit():IfcIoSteps<number>{
  if(invalidUnitRoster||snapshot.entities.length>DEFAULT_LENGTH_UNIT_LIMITS.entities)throw Error("slab-opening.unit");
  const closure:IfcEntity[]=[],queued=new Set<bigint>(),pending:bigint[]=[];let cursor=0,steps=0;
  const add=(id:bigint|undefined)=>{if(id!==undefined&&rows.has(id)&&!queued.has(id)){queued.add(id);pending.push(id);}};
  add(projectId);
  const assignmentId=reference(rows.get(projectId)!.args[8]);add(assignmentId);
  const assignment=assignmentId===undefined?undefined:rows.get(assignmentId),units=assignment?.args[0];
  if(units?.kind==="aggregate"){
   if(units.value.length>DEFAULT_LENGTH_UNIT_LIMITS.references)throw Error("slab-opening.unit");
   for(const value of units.value){add(reference(value));if(++steps%512===0)yield;}
  }
  while(cursor<pending.length){
   const row=rows.get(pending[cursor++]!);if(row){closure.push(row);
    if((row.name==="IFCCONVERSIONBASEDUNIT"||row.name==="IFCCONVERSIONBASEDUNITWITHOFFSET")&&row.args[1]?.kind==="enum"&&row.args[1].value==="LENGTHUNIT"){add(reference(row.args[0]));add(reference(row.args[3]));}
    if(row.name==="IFCMEASUREWITHUNIT")add(reference(row.args[1]));
   }
   if(++steps%512===0)yield;
  }
  const graph=new Ifc4GeometryGraph({...snapshot,entities:closure}),work=new LengthUnitWork(projectId,0n);
  try{let unit=work.advance(graph,0n,512);while(unit.status==="pending"){yield;unit=work.advance(graph,0n,512);}if(unit.status!=="resolved"||!Number.isFinite(unit.metresPerUnit)||unit.metresPerUnit<=0)throw Error("slab-opening.unit");return unit.metresPerUnit;}finally{while(!work.close(512))yield;}
 }
 const scale=await runIfcIoSteps(resolveUnit(),{...control,batchSize:1},"slab-opening-units");
 const measure=(row:IfcEntity,key:string)=>{const value=ifcNumber(declaredField(row,key).value),result=value*scale;if(!Number.isFinite(result)||result<=0)throw Error("slab-opening.dimension");return result;};
 const predefined=declaredField(opening,"PREDEFINEDTYPE").value,domain=ifc4x3Catalog.types.IFCOPENINGELEMENTTYPEENUM;if(predefined?.kind!=="unset"&&(predefined?.kind!=="enum"||domain?.kind!=="enum"||!domain.members.includes(predefined.value)))throw Error("slab-opening.predefined");
 const base={host:hostId,opening:openingId,relation:relation.id,placement:placement.id,hostPlacement:hostPlacement.id,placementKind,predefinedType:predefined.kind==="enum"?predefined.value:null,profile:profile.id,solid:solid.id,depth:measure(solid,"DEPTH")} satisfies Omit<SlabOpeningInspection,"shape">;
 await ifcCheckpoint(control,"slab-opening-complete",scanned,scanned);
 return profile.name==="IFCCIRCLEPROFILEDEF"?{...base,shape:"circle",radius:measure(profile,"RADIUS")}:{...base,shape:"rectangle",width:measure(profile,"XDIM"),height:measure(profile,"YDIM")};
}
