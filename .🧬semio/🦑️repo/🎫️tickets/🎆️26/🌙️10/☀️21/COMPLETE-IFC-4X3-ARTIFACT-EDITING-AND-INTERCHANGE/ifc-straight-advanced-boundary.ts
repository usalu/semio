/** 🪢 Reads explicit straight 3D source edges and ordered bounds for a narrow AdvancedFace subset. */
import {ifcNumber} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import type {IfcEntity,IfcValue} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts";

type Point=readonly [number,number,number];
type Lookup=(id:bigint)=>IfcEntity|undefined;
interface StraightEdge3d {
  readonly id:bigint;
  readonly curveId:bigint;
  readonly startId:bigint;
  readonly endId:bigint;
  readonly start:Point;
  readonly end:Point;
}

function entity(lookup:Lookup,id:bigint,name:string,length:number):IfcEntity {
  const value=lookup(id);
  if(value?.id!==id||value.name!==name||value.args.length!==length)throw Error("ifc.brep.declaration");
  return value;
}

function ref(value:IfcValue|undefined):bigint {
  if(value?.kind!=="reference")throw Error("ifc.brep.reference");
  return value.value;
}

function list(value:IfcValue|undefined,length:number):readonly IfcValue[] {
  if(value?.kind!=="aggregate"||value.value.length!==length)throw Error("ifc.brep.boundary-list");
  return value.value;
}

function sense(value:IfcValue|undefined):boolean {
  if(value?.kind!=="enum"||(value.value!=="T"&&value.value!=="F"))throw Error("ifc.brep.edge-sense");
  return value.value==="T";
}

function cartesianPoint(lookup:Lookup,id:bigint):Point {
  const coordinates=entity(lookup,id,"IFCCARTESIANPOINT",1).args[0];
  if(coordinates?.kind!=="aggregate"||coordinates.value.length!==3)throw Error("ifc.brep.edge-dimension");
  const [x,y,z]=coordinates.value;
  return [ifcNumber(x),ifcNumber(y),ifcNumber(z)];
}

function samePoint(left:Point,right:Point):boolean {
  return left[0]===right[0]&&left[1]===right[1]&&left[2]===right[2];
}

function reverseEdge(edge:StraightEdge3d):StraightEdge3d {
  return {...edge,startId:edge.endId,endId:edge.startId,start:edge.end,end:edge.start};
}

/** 📐 Checks the authored straight polyline against both explicit 3D vertex points and edge sense. */
export function readIfcStraightEdge3d(lookup:Lookup,id:bigint):StraightEdge3d {
  const [from,to,curve,sameSense]=entity(lookup,id,"IFCEDGECURVE",4).args;
  const startId=ref(from),endId=ref(to),curveId=ref(curve);
  const a=entity(lookup,startId,"IFCVERTEXPOINT",1),b=entity(lookup,endId,"IFCVERTEXPOINT",1);
  const start=cartesianPoint(lookup,ref(a.args[0])),end=cartesianPoint(lookup,ref(b.args[0]));
  const [first,second]=list(entity(lookup,curveId,"IFCPOLYLINE",1).args[0],2);
  const forward=sense(sameSense);
  const points=[cartesianPoint(lookup,ref(first)),cartesianPoint(lookup,ref(second))] as const;
  if(samePoint(start,end)||!samePoint(points[forward?0:1],start)||!samePoint(points[forward?1:0],end))throw Error("ifc.brep.edge-endpoint");
  return {id,curveId,startId,endId,start,end};
}

/** 🌐 Checks a four-edge outer bound and returns its directed loop independently of the surface orientation. */
export function readIfcStraightAdvancedBoundary(lookup:Lookup,faceId:bigint) {
  const [bounds,surface,faceSense]=entity(lookup,faceId,"IFCADVANCEDFACE",3).args;
  const surfaceId=ref(surface),support=lookup(surfaceId);
  if(support?.id!==surfaceId||(support.name!=="IFCPLANE"&&support.name!=="IFCBSPLINESURFACEWITHKNOTS"))throw Error("ifc.brep.supporting-surface");
  const [loopRef,boundSense]=entity(lookup,ref(list(bounds,1)[0]),"IFCFACEOUTERBOUND",2).args;
  const members=list(entity(lookup,ref(loopRef),"IFCEDGELOOP",1).args[0],4);
  const edges=members.map(member=>{
    const [derivedStart,derivedEnd,edge,direction]=entity(lookup,ref(member),"IFCORIENTEDEDGE",4).args;
    if(derivedStart?.kind!=="derived"||derivedEnd?.kind!=="derived")throw Error("ifc.brep.oriented-vertices");
    const segment=readIfcStraightEdge3d(lookup,ref(edge));
    return sense(direction)?segment:reverseEdge(segment);
  });
  if(new Set(edges.map(edge=>edge.id)).size!==4||new Set(edges.map(edge=>edge.startId)).size!==4||
     edges.some((edge,index)=>edge.endId!==edges[(index+1)%edges.length]!.startId))throw Error("ifc.brep.loop-continuity");
  return {surfaceId,sameSense:sense(faceSense),edges:sense(boundSense)?edges:edges.toReversed().map(reverseEdge)};
}
