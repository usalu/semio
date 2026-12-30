/** 📏 Shares exact planar collinearity between straight grid and section path evaluation. */
import assert from "node:assert/strict";
import {existsSync,readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {rectangularSectionedSource,sectioned} from "./ifc-rectangular-sectioned-solid-overlay.ts";

const directory=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry");
export const grid=join(directory,"grid-placement.ts"),planar=join(directory,"planar-collinearity.ts");
const once=(source:string,old:string,result:string)=>{
  assert.equal(source.split(old).length,2,old);
  return source.replace(old,()=>result);
};

export function directrixUpdates():Map<string,string> {
  const ordinaryGrid=readFileSync(grid,"utf8");
  const ordinarySection=readFileSync(sectioned,"utf8");
  assert.ok(!existsSync(planar));
  const exactBlock=ordinaryGrid.match(/const axisWord = new DataView[\s\S]*?(?=\/\*\* 📏 Resolves)/u)?.[0];
  assert.ok(exactBlock);
  const shared=exactBlock.replaceAll("gridCoordinateWord","coordinateWord")
    .replace("function collinearGridPoints(first:GridPoint,middle:GridPoint,last:GridPoint)","export function ifcPlanarCollinear(first:PlanarPoint,middle:PlanarPoint,last:PlanarPoint)")
    .replace("[...first,...middle,...last]","[first[0],first[1],middle[0],middle[1],last[0],last[1]]");
  const module='/** 🔬 Exact orientation of finite authored IFC planar coordinates. */'+'\ntype PlanarPoint=readonly [number,number,...number[]];\n\n'+shared.trimEnd()+"\n";
  const updatedGrid=once(ordinaryGrid,exactBlock,"").replace("collinearGridPoints(first,point,last)","ifcPlanarCollinear(first,point,last)");
  let source=ordinarySection.includes("function rectangle(")?ordinarySection:rectangularSectionedSource(ordinarySection);
  const old=source.match(/  if\(directrix\.name!=="IFCPOLYLINE"\)[\s\S]*?(?=  const profiles=)/u)?.[0];
  assert.ok(old);
  source=once(source,old,`  const {from,dx,dy,length}=yield* directrixFrame(graph,directrix,Math.min(policy.maxSegments+1,Math.floor(limit/3)));
  if(!(scale>0)||!Number.isFinite(scale))refuse("The sectioned solid requires finite positive length units");
`);
  source=once(source,"function station(","function* indexedDirectrix(graph:IfcGeometryGraph,directrix:IfcEntity,maxPoints:number):IfcIoSteps<RingPoint[]> {\n  exact(directrix,[\"IFCINDEXEDPOLYCURVE\"]);\n  const list=graph.ref(directrix.args[0]),segments=directrix.args[1]!,self=directrix.args[2]!;\n  exact(list,[\"IFCCARTESIANPOINTLIST3D\"]);\n  if(self.kind!==\"unset\"&&(self.kind!==\"enum\"||self.value!==\"F\"))\n    refuse(\"The indexed section directrix cannot self-intersect\");\n  const rows=ifcAggregate(list.args[0]);\n  if(rows.length<2||rows.length>maxPoints)refuse(\"The indexed section directrix exceeds its point grant\");\n  const points:RingPoint[]=[];\n  for(const entry of rows){\n    yield;\n    const coordinates=ifcAggregate(entry);\n    if(coordinates.length!==3)refuse(\"The indexed section directrix requires three-dimensional coordinates\");\n    const point=coordinates.map(ifcNumber) as RingPoint;\n    if(!point.every(Number.isFinite))refuse(\"The indexed section directrix requires finite coordinates\");\n    points.push(point);\n  }\n  if(segments.kind===\"unset\")return points;\n  const path:RingPoint[]=[];\n  let previous:number|undefined;\n  for(const segment of ifcAggregate(segments)){\n    yield;\n    if(segment.kind!==\"typedValue\"||segment.value.name!==\"IFCLINEINDEX\"||segment.value.items.length!==1)\n      return refuse(\"The indexed section directrix requires only straight line indices\");\n    const indices=ifcAggregate(segment.value.items[0]);\n    if(indices.length<2||path.length+indices.length-(previous===undefined?0:1)>maxPoints)\n      refuse(\"The indexed section directrix exceeds its line point grant\");\n    for(let i=0;i<indices.length;i++){\n      yield;\n      const value=indices[i]!;\n      if(value.kind!==\"integer\"||value.value<1n||value.value>BigInt(points.length))\n        return refuse(\"The indexed section directrix requires valid coordinate references\");\n      const at=Number(value.value)-1;\n      if(i!==0||previous===undefined)path.push(points[at]!);\n      else if(at!==previous)refuse(\"The indexed section directrix requires consecutive line indices\");\n      previous=at;\n    }\n  }\n  return path;\n}\n\nfunction* directrixFrame(graph:IfcGeometryGraph,directrix:IfcEntity,maxPoints:number):IfcIoSteps<{\n  from:RingPoint;dx:number;dy:number;length:number;\n}> {\n  let points:RingPoint[];\n  if(directrix.name===\"IFCPOLYLINE\"){\n    exact(directrix,[\"IFCPOLYLINE\"]);\n    const refs=ifcAggregate(directrix.args[0]);\n    if(refs.length<2||refs.length>maxPoints)refuse(\"The section polyline requires a bounded point roster\");\n    points=[];\n    for(const ref of refs){\n      yield;\n      const point=cartesian(graph,ref,3);\n      if(!point.every(Number.isFinite))refuse(\"The section polyline requires finite coordinates\");\n      points.push(point);\n    }\n  }else if(directrix.name===\"IFCINDEXEDPOLYCURVE\")points=yield* indexedDirectrix(graph,directrix,maxPoints);\n  else return refuse(\"The sectioned solid requires a straight horizontal polyline or indexed line directrix\");\n\n  const from=points[0],to=points.at(-1);\n  if(!from||!to||from[2]!==to[2])return refuse(\"The section directrix requires distinct horizontal endpoints\");\n  const dx=to[0]-from[0],dy=to[1]-from[1],length=Math.hypot(dx,dy);\n  if(!(length>0)||!Number.isFinite(length))refuse(\"The section directrix requires a finite positive length\");\n  const axis=Math.abs(dx)>=Math.abs(dy)?0:1,forward=to[axis]>from[axis];\n  let previous=from[axis];\n  for(let i=1;i<points.length-1;i++){\n    yield;\n    const point=points[i]!,at=point[axis];\n    if(point[2]!==from[2]||(forward?at<=previous||at>=to[axis]:at>=previous||at<=to[axis])||\n       !ifcPlanarCollinear(from,point,to))refuse(\"The section directrix must remain horizontal, collinear and ordered\");\n    previous=at;\n  }\n  return {from,dx,dy,length};\n}\n\n"+"function station(");
  const declaration='import {ifcPlanarCollinear} from "./planar-collinearity.ts";\n';
  const insert=(input:string)=>input.replace(/(\*\/\n)/u,"$1"+declaration);
  return new Map([[sectioned,insert(source)],[grid,insert(updatedGrid)],[planar,module]]);
}
