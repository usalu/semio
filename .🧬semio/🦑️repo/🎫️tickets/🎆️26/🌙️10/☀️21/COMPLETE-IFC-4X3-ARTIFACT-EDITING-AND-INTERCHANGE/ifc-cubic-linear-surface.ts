/** 🎚️ Evaluates exact authored, nonrational cubic-linear single-span IFC surfaces. */
import {ifcNumber} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import type {IfcEntity,IfcValue} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts";

type Point=readonly [number,number,number];
type Pair<T>=readonly [T,T];
type CubicPoints=readonly [Point,Point,Point,Point];
type Lookup=(id:bigint)=>IfcEntity|undefined;

function list(node:IfcValue|undefined,length:number):readonly IfcValue[]{
  if(node?.kind!=="aggregate"||node.value.length!==length)throw Error("ifc.surface.control-list");
  return node.value;
}

function integer(node:IfcValue|undefined,value:bigint):boolean{
  return node?.kind==="integer"&&node.value===value;
}

function open(node:IfcValue|undefined):boolean{
  return node?.kind==="enum"&&node.value==="F";
}

function knotDomain(node:IfcValue|undefined):Pair<number>{
  const values=list(node,2),start=ifcNumber(values[0]),end=ifcNumber(values[1]);
  if(!(end>start)||!Number.isFinite(end-start))throw Error("ifc.surface.knot-domain");
  return Object.freeze([start,end]);
}

function point(lookup:Lookup,reference:IfcValue|undefined):Point{
  if(reference?.kind!=="reference")throw Error("ifc.surface.control-point");
  const owner=lookup(reference.value);
  if(owner?.id!==reference.value||owner.name!=="IFCCARTESIANPOINT"||owner.args.length!==1)throw Error("ifc.surface.control-point");
  const coordinates=list(owner.args[0],3);
  return [ifcNumber(coordinates[0]),ifcNumber(coordinates[1]),ifcNumber(coordinates[2])];
}

function pointPair(lookup:Lookup,row:IfcValue|undefined):Pair<Point>{
  const nodes=list(row,2);
  return [point(lookup,nodes[0]),point(lookup,nodes[1])];
}

function normalize(domain:Pair<number>,value:number):number{
  if(!Number.isFinite(value)||value<domain[0]||value>domain[1])throw RangeError("ifc.surface.parameter");
  return (value-domain[0])/(domain[1]-domain[0]);
}

function mix(a:Point,b:Point,t:number):Point{
  if(t===0)return [...a];
  if(t===1)return [...b];
  const s=1-t;
  return [s*a[0]+t*b[0],s*a[1]+t*b[1],s*a[2]+t*b[2]];
}

function evaluateCubic([a,b,c,d]:CubicPoints,t:number):Point{
  const ab=mix(a,b,t),bc=mix(b,c,t),cd=mix(c,d,t);
  return mix(mix(ab,bc,t),mix(bc,cd,t),t);
}

/** 🪢 Admits one sampled surface patch in its authored knot domain. */
export function admitIfcCubicLinearSurface(lookup:Lookup,id:bigint){
  const entity=lookup(id);
  if(entity?.id!==id||entity.name!=="IFCBSPLINESURFACEWITHKNOTS"||entity.args.length!==12)
    throw Error("ifc.surface.declaration");
  const args=entity.args;
  const uMultiplicity=list(args[7],2),vMultiplicity=list(args[8],2);
  if(!integer(args[0],3n)||!integer(args[1],1n)||
     !uMultiplicity.every(value=>integer(value,4n))||!vMultiplicity.every(value=>integer(value,2n))||
     !open(args[4])||!open(args[5]))throw Error("ifc.surface.span");
  const u=knotDomain(args[9]),v=knotDomain(args[10]);
  const rows=list(args[2],4);
  const a=pointPair(lookup,rows[0]),b=pointPair(lookup,rows[1]),c=pointPair(lookup,rows[2]),d=pointPair(lookup,rows[3]);
  const start:CubicPoints=[a[0],b[0],c[0],d[0]],end:CubicPoints=[a[1],b[1],c[1],d[1]];
  return {
    domain:Object.freeze({u,v}),
    sample(uParameter:number,vParameter:number):Point{
      const s=normalize(u,uParameter),t=normalize(v,vParameter);
      const result=mix(evaluateCubic(start,s),evaluateCubic(end,s),t);
      if(!result.every(Number.isFinite))throw Error("ifc.surface.sample");
      return result;
    },
  };
}
