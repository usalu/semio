/** 🔧 Introduces the native gradient section proposal into existing preview entries. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {join,resolve} from "node:path";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io");
const geometry=join(root,"geometry.ts"),type=join(root,"type-preview.ts"),sectioned=join(root,"geometry","sectioned-solid.ts");
const path=join(root,"geometry","gradient-path.ts"),math=join(root,"geometry","alignment-planar-pose.ts");
const once=(source:string,old:string,result:string)=>{
  assert.equal(source.split(old).length,2,old);
  return source.replace(old,()=>result);
};
const read=(file:string)=>readFileSync(file,"utf8");
const native="ifcHorizontalSectionedSolidSteps",prior="ifcStraightSectionedSolidSteps";

export function gradientMeshUpdates():Map<string,string> {
  let section=read(sectioned).replaceAll(prior,native);
  const dependency='import {ifcGeometryEntity as exact} from "./source.ts";';
  section=once(section,dependency,'import {ifcGeometryEntity as exact,ifcGeometryFieldSteps as field} from "./source.ts";\nimport {gradientPathSteps} from "./gradient-path.ts";');
  const declaration='/** 🏗️ Sweeps repeated arbitrary sections and matching axis-aligned rectangular sections. */';
  section=once(section,declaration,"function* curvedSections(graph:IfcGeometryGraph,item:IfcEntity,directrix:IfcEntity,representation:IfcEntity|undefined,world:IfcMatrix,scale:number,policy:IfcCurveSampling,limit:number):IfcIoSteps<Pick<IfcTriangleMesh,\"positions\"|\"indices\">> {\n  if(!representation)return refuse(\"The gradient section requires a directly represented geometry context\");\n  const represented=graph.ref(representation.args[0]);\n  const context=represented.name===\"IFCGEOMETRICREPRESENTATIONSUBCONTEXT\"?graph.ref(represented.args[6]):represented;\n  exact(context,[\"IFCGEOMETRICREPRESENTATIONCONTEXT\"]);\n  const precision=ifcNumber(yield* field(graph,context,\"IFCGEOMETRICREPRESENTATIONCONTEXT\",\"Precision\"));\n  const profiles=ifcAggregate(item.args[1]),placements=ifcAggregate(item.args[2]);\n  if(profiles.length!==2||placements.length!==2)return refuse(\"A gradient section requires two locations and one repeated closed profile\");\n  const profile=graph.ref(profiles[0]);\n  if(profile.id!==graph.ref(profiles[1]).id||profile.name!==\"IFCARBITRARYCLOSEDPROFILEDEF\")\n    refuse(\"A gradient section requires the same authored closed profile at both locations\");\n  const curve=graph.ref(profile.args[2]);\n  if(curve.name===\"IFCINDEXEDPOLYCURVE\"&&curve.args[1]?.kind!==\"unset\"){\n    for(const segment of ifcAggregate(curve.args[1])){\n      yield;\n      if(segment.kind!==\"typedValue\"||segment.value.name!==\"IFCLINEINDEX\")refuse(\"A gradient section requires a straight-edged profile\");\n    }\n  }\n  const points=yield* profilePoints(graph,profile,world,scale,policy,limit);\n  let radius=0;\n  for(const [x,y] of points){yield;radius=Math.max(radius,Math.hypot(x,y));}\n  const worldNorm=Math.hypot(world[0],world[1],world[2],world[4],world[5],world[6],world[8],world[9],world[10]);\n  const metres=worldNorm*scale;\n  if(!(metres>0)||!Number.isFinite(metres))refuse(\"The gradient section requires a finite represented placement and scale\");\n  const tolerance=Math.max(policy.absoluteChordErrorMetres/metres,policy.relativeChordError*radius);\n  if(!(tolerance>0)||!Number.isFinite(tolerance))refuse(\"The gradient section requires a positive finite sampling tolerance\");\n  const path=yield* gradientPathSteps(graph,directrix,Math.min(precision,tolerance),policy.maxSegments,radius);\n  const first=station(graph,placements[0]!,directrix),last=station(graph,placements[1]!,directrix),span=last-first;\n  if(first<0||last>path.length||!(span>0))refuse(\"Gradient section stations must increase within the native curve length\");\n  const curvature=path.curvatureBound;\n  if(!Number.isFinite(radius)||radius*curvature>0.25||span*curvature>Math.PI/3)\n    refuse(\"The gradient section bend exceeds the represented profile envelope\");\n  const spacing=curvature===0?span:Math.min(Math.sqrt(4*tolerance/curvature),0.05/curvature);\n  const sections:{depth:number;points:RingPoint[]}[]=[{depth:first,points}];\n  let previous=first;\n  for(const endpoint of [...path.knots,last]){\n    yield;\n    if(endpoint<=first||endpoint>last)continue;\n    const count=Math.ceil((endpoint-previous)/spacing),remaining=sections.length-1+count;\n    if(!Number.isSafeInteger(count)||count<=0||remaining>policy.maxSegments||3*points.length*(3*remaining+3)>limit)\n      refuse(\"The gradient section samples exceed their original curve or mesh grant\");\n    for(let i=1;i<=count;i++){yield;sections.push({depth:i===count?endpoint:previous+i/count*(endpoint-previous),points});}\n    previous=endpoint;\n    if(endpoint===last)break;\n  }\n  return yield* sectionMesh(sections,limit,depth=>{\n    const {origin,left,up}=path.at(depth);\n    return ([x,y])=>ifcTransform(world,[origin[0]+left[0]*x+up[0]*y,origin[1]+left[1]*x+up[1]*y,origin[2]+left[2]*x+up[2]*y]).map(n=>n*scale) as RingPoint;\n  });\n}\n\n"+'/** 🏗️ Sweeps native constant or rectangular sections over their supported horizontal directrices. */');
  const signature='scale:number,policy:IfcCurveSampling,limit:number):IfcIoSteps<Pick<IfcTriangleMesh,"positions"|"indices">> {\n  exact(item';
  section=once(section,signature,signature.replace('limit:number)', 'limit:number,representation?:IfcEntity)'));
  const anchor='  const directrix=graph.ref(item.args[0]);';
  section=once(section,anchor,anchor+'\n  if(directrix.name==="IFCGRADIENTCURVE")return yield* curvedSections(graph,item,directrix,representation,world,scale,policy,limit);');
  const meshStart='  const points=sections[0]!.points,ring=';
  section=once(section,meshStart,`  return yield* sectionMesh(sections,limit,depth=>point=>ifcTransform(frame,[point[0],point[1],depth]).map(n=>n*scale) as RingPoint);
}

function* sectionMesh(sections:{depth:number;points:RingPoint[]}[],limit:number,projectAt:(depth:number)=>(point:RingPoint)=>RingPoint):IfcIoSteps<Pick<IfcTriangleMesh,"positions"|"indices">> {
`+meshStart);
  section=once(section,`    for(const {depth,points} of sections)for(const point of points){
      yield;
      const at=ifcTransform(frame,[point[0],point[1],depth]).map(n=>n*scale) as RingPoint;
      writer.point(vertices.length,...at);
      vertices.push(at);
    }`,`    for(const {depth,points} of sections){
      const project=projectAt(depth);
      for(const point of points){
        yield;
        const at=project(point);
        writer.point(vertices.length,...at);
        vertices.push(at);
      }
    }`);
  let geom=read(geometry).replaceAll(prior,native);
  const occurrence=native+'(graph,item,frame,scale,captured.curveSampling,remainingValues)';
  geom=once(geom,occurrence,occurrence.replace('remainingValues)','remainingValues,top.id===item.id?representation:undefined)'));
  let types=read(type).replaceAll(prior,native);
  const typed=native+'(graph,item,world,scale,captured.curveSampling,remaining)';
  const context='ifcAggregate(representation.args[3]).some(ref=>ref.kind==="reference"&&ref.value===item.id)?representation:undefined';
  types=once(types,typed,typed.replace('remaining)','remaining,'+context+')'));
  return new Map([[geometry,geom],[type,types],[sectioned,section],[path,read(join(import.meta.dirname,"ifc-section-gradient-path-candidate.ts"))],[math,read(join(import.meta.dirname,"ifc-section-gradient-math-candidate.ts"))]]);
}
