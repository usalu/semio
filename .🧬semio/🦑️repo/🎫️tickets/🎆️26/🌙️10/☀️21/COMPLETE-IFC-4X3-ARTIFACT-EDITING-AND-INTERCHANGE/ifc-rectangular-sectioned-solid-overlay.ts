/** 🛤️ Adds exact native straight sweeps between rectangular section profiles. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";

export const sectioned=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry/sectioned-solid.ts");
const once=(source:string,old:string,result:string)=>{
  assert.equal(source.split(old).length,2,old);
  return source.replace(old,()=>result);
};

export function rectangularSectionedSource(source=readFileSync(sectioned,"utf8")):string {
  source=once(source,"Projects a constant native section along a straight horizontal IFC directrix.","Projects native sections along a straight horizontal IFC directrix.");
  source=once(source,'if(point.args.slice(1,4).some(v=>v.kind!=="unset"&&ifcNumber(v)!==0)||graph.ref(point.args[4]).id!==directrix.id)',
    'if(point.args[3]?.kind!=="unset"||point.args.slice(1,3).some(v=>v.kind!=="unset"&&ifcNumber(v)!==0)||graph.ref(point.args[4]).id!==directrix.id)');
  source=once(source,"function* counterclockwise",`function rectangle(graph:IfcGeometryGraph,profile:IfcEntity):RingPoint[] {
  if(profile.name!=="IFCRECTANGLEPROFILEDEF")return refuse("Varying sections require matching rectangular profiles");
  exact(profile,["IFCRECTANGLEPROFILEDEF"]);
  const kind=profile.args[0];
  if(kind?.kind!=="enum"||kind.value!=="AREA")refuse("A closed area section is required");
  const width=ifcNumber(profile.args[3])/2,height=ifcNumber(profile.args[4])/2;
  if(!(width>0&&height>0))refuse("A rectangular section requires positive finite dimensions");
  let x=0,y=0;
  if(profile.args[2]?.kind!=="unset"){
    const placement=graph.ref(profile.args[2]);
    exact(placement,["IFCAXIS2PLACEMENT2D"]);
    if(placement.args[1]?.kind!=="unset")refuse("Rectangular sections require the default profile direction");
    [x,y]=cartesian(graph,placement.args[0],2);
  }
  const left=x-width,right=x+width,base=y-height,top=y+height;
  if(!(left<right&&base<top)||![left,right,base,top].every(Number.isFinite))
    refuse("A rectangular section collapses at represented precision");
  return [[left,base,0],[right,base,0],[right,top,0],[left,top,0]];
}

function* counterclockwise`);
  source=once(source,"Sweeps explicitly repeated sections without inventing interpolation or curved alignment.","Sweeps repeated arbitrary sections and matching axis-aligned rectangular sections.");
  const old=`  const profile=graph.ref(profiles[0]);
  let first=0,last=-Infinity;
  for(let i=0;i<profiles.length;i++){
    yield;
    const at=station(graph,placements[i]!,directrix);
    if(graph.ref(profiles[i]).id!==profile.id||at<0||at>length||at<=last)
      refuse("Constant profiles require increasing stations on their declared straight directrix");
    if(i===0)first=at;
    last=at;
  }`;
  const next=`  const profile=graph.ref(profiles[0]),rectangular=profile.name==="IFCRECTANGLEPROFILEDEF";
  if(rectangular&&(policy.maxSegments<4||36*profiles.length-12>limit))
    refuse("The rectangular section roster exceeds its point or mesh grant");
  const sections:{depth:number;points:RingPoint[]}[]=[];
  let first=0,last=-Infinity;
  for(let i=0;i<profiles.length;i++){
    yield;
    const at=station(graph,placements[i]!,directrix),section=graph.ref(profiles[i]);
    if(at<0||at>length||at<=last)refuse("Sections require increasing stations on their declared straight directrix");
    if(rectangular)sections.push({depth:at,points:rectangle(graph,section)});
    else if(section.id!==profile.id)refuse("Arbitrary sections require the same closed profile at every station");
    if(i===0)first=at;
    last=at;
  }`;
  source=once(source,old,next);
  source=once(source,`  const points=yield* profilePoints(graph,profile,frame,scale,policy,limit);
  const ring=yield* counterclockwise(points),caps=yield* triangulateRingsSteps(points,[ring]),size=points.length;
  const writer=ifcArrayMeshWriterFactory(limit)(size*2,caps.length*2+size*2);`,
    `  if(!rectangular){
    const points=yield* profilePoints(graph,profile,frame,scale,policy,limit);
    sections.push({depth:first,points},{depth:last,points});
  }
  const points=sections[0]!.points,ring=yield* counterclockwise(points),caps=yield* triangulateRingsSteps(points,[ring]),size=points.length;
  const final=(sections.length-1)*size;
  const writer=ifcArrayMeshWriterFactory(limit)(size*sections.length,caps.length*2+final*2);`);
  source=once(source,"for(const depth of [first,last])for(const point of points){","for(const {depth,points} of sections)for(const point of points){");
  return once(source,`    for(const [a,b,c] of caps){yield;triangle(a,c,b);triangle(a+size,b+size,c+size);}
    for(let i=0;i<ring.length;i++){
      yield;
      const a=ring[i]!,b=ring[(i+1)%ring.length]!;
      triangle(a,b,b+size);
      triangle(a,b+size,a+size);
    }`,
    `    for(const [a,b,c] of caps){yield;triangle(a,c,b);triangle(a+final,b+final,c+final);}
    for(let offset=0;offset<final;offset+=size)for(let i=0;i<ring.length;i++){
      yield;
      const a=offset+ring[i]!,b=offset+ring[(i+1)%ring.length]!;
      triangle(a,b,b+size);
      triangle(a,b+size,a+size);
    }`);
}
