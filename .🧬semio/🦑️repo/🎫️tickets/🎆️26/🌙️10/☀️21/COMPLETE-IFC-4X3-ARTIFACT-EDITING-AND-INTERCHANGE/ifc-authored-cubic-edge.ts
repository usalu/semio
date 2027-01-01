/** 🪢 Verifies one explicit clamped 3D cubic edge on an authored surface boundary. */
import {ifcNumber} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import type {IfcEntity,IfcValue} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts";
import {admitIfcCubicLinearSurface} from "./ifc-cubic-linear-surface.ts";
type Lookup=(id:bigint)=>IfcEntity|undefined;
const list=(value:IfcValue|undefined,length:number)=>{if(value?.kind!=="aggregate"||value.value.length!==length)throw Error("edge.list");return value.value};
const id=(value:IfcValue|undefined)=>{if(value?.kind!=="reference"||value.value<=0n)throw Error("edge.reference");return value.value};
const flag=(value:IfcValue|undefined)=>{if(value?.kind!=="enum"||(value.value!=="T"&&value.value!=="F"))throw Error("edge.logical");return value.value==="T"};
const int=(value:IfcValue|undefined,n:bigint)=>value?.kind==="integer"&&value.value===n;
function entity(lookup:Lookup,key:bigint,name:string,count:number){const value=lookup(key);if(value?.id!==key||value.name!==name||value.args.length!==count||value.complex?.length)throw Error("edge.entity");return value}
/** 🔍 Certifies one boundary association; it does not certify the other edges or the shell. */
export function verifyAuthoredCubicEdge(lookup:Lookup,faceId:bigint,orientedId:bigint){
 const face=entity(lookup,faceId,"IFCADVANCEDFACE",3),bound=entity(lookup,id(list(face.args[0],1)[0]),"IFCFACEOUTERBOUND",2),boundForward=flag(bound.args[1]);
 flag(face.args[2]);
 const loop=entity(lookup,id(bound.args[0]),"IFCEDGELOOP",1),members=list(loop.args[0],4).map(id);
 if(new Set(members).size!==4||!members.includes(orientedId))throw Error("edge.membership");
 const oriented=entity(lookup,orientedId,"IFCORIENTEDEDGE",4),orientedForward=flag(oriented.args[3]);
 if(oriented.args[0]?.kind!=="derived"||oriented.args[1]?.kind!=="derived")throw Error("edge.oriented");
 const edge=entity(lookup,id(oriented.args[2]),"IFCEDGECURVE",4);if(!flag(edge.args[3]))throw Error("edge.sense");
 const curve=entity(lookup,id(edge.args[2]),"IFCBSPLINECURVEWITHKNOTS",8);
 if(!int(curve.args[0],3n)||flag(curve.args[3])||flag(curve.args[4])||!list(curve.args[5],2).every(value=>int(value,4n)))throw Error("edge.curve");
 const knots=list(curve.args[6],2).map(ifcNumber);if(!knots.every(Number.isFinite)||!(knots[1]!>knots[0]!))throw Error("edge.knots");
 const controls=list(curve.args[1],4).map(id);
 for(const key of controls){const point=entity(lookup,key,"IFCCARTESIANPOINT",1),coordinates=list(point.args[0],3).map(ifcNumber);if(!coordinates.every(Number.isFinite))throw Error("edge.point")}
 const start=entity(lookup,id(edge.args[0]),"IFCVERTEXPOINT",1),end=entity(lookup,id(edge.args[1]),"IFCVERTEXPOINT",1);
 if(id(start.args[0])!==controls[0]||id(end.args[0])!==controls[3]||controls[0]===controls[3])throw Error("edge.endpoint");
 const surfaceId=id(face.args[1]),surface=entity(lookup,surfaceId,"IFCBSPLINESURFACEWITHKNOTS",12);if(flag(surface.args[6]))throw Error("edge.surface");
 const patch=admitIfcCubicLinearSurface(lookup,surfaceId),rows=list(surface.args[2],4);for(const row of rows)for(const value of list(row,2)){const point=entity(lookup,id(value),"IFCCARTESIANPOINT",1);if(!list(point.args[0],3).map(ifcNumber).every(Number.isFinite))throw Error("edge.point");}const columns=[0,1].filter(column=>rows.every((row,index)=>id(list(row,2)[column])===controls[index]));
 if(columns.length!==1)throw Error("edge.boundary");
 return Object.freeze({status:"edge-on-surface-only" as const,face:faceId,surface:surfaceId,edge:edge.id,curve:curve.id,oriented:orientedId,orientedForward,boundForward,column:columns[0]!,controls:Object.freeze(controls),curveDomain:Object.freeze(knots),surfaceDomain:patch.domain.u});
}
