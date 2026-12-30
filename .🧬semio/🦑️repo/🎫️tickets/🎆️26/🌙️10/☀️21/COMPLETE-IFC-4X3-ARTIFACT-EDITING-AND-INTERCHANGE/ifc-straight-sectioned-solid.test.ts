/** 🔻 Checks exact native section placement and independently measured closed-solid geometry. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {Box3,BoxGeometry} from "three";
import {root,makeStraightSectionedSolid} from "./ifc-straight-sectioned-solid-fixture.ts";
import vector from "./ifc-straight-sectioned-solid.json";

const {parseIfc4x3Step}=await import(pathToFileURL(resolve(root,"🚪️io/step.ts")).href);
const {extractIfc4x3Triangles}=await import(pathToFileURL(resolve(root,"🚪️io/geometry.ts")).href);
const render=async(source:string)=>extractIfc4x3Triangles(await parseIfc4x3Step(source));

function signedVolume(positions:number[][],indices:number[]):number {
  let total=0;
  for(let i=0;i<indices.length;i+=3){
    const a=positions[indices[i]!]!,b=positions[indices[i+1]!]!,c=positions[indices[i+2]!]!;
    total+=a[0]!*(b[1]!*c[2]!-b[2]!*c[1]!)+a[1]!*(b[2]!*c[0]!-b[0]!*c[2]!)+a[2]!*(b[0]!*c[1]!-b[1]!*c[0]!);
  }
  return total/6;
}

test("constant IFC4.3 section on a straight horizontal directrix is watertight and measured in SI",async()=>{
  const result=await render(await makeStraightSectionedSolid());
  expect(result.diagnostics).toEqual([]);
  const mesh=result.artifact.find((item:{productId:bigint})=>item.productId===BigInt(vector.product));
  expect(mesh.entityId).toBe(BigInt(vector.item));
  expect(mesh.positions).toHaveLength(vector.vertexCount);
  expect(mesh.indices).toHaveLength(vector.triangles*3);
  const a=vector.bounds[0]!,b=vector.bounds[1]!,extent=b.map((value,i)=>value-a[i]!);
  const expected=new BoxGeometry(extent[0],extent[1],extent[2]);
  expected.translate(...a.map((value,i)=>value+extent[i]!/2) as [number,number,number]);
  const box=new Box3().setFromBufferAttribute(expected.attributes.position);
  const observed=Array.from({length:3},(_,axis)=>mesh.positions.map((row:number[])=>row[axis]));
  expect([observed.map(values=>Math.min(...values)),observed.map(values=>Math.max(...values))]).toEqual([box.min.toArray(),box.max.toArray()]);
  const position=expected.attributes.position,index=expected.index!;
  const oracle=Array.from({length:position.count},(_,i)=>[position.getX(i),position.getY(i),position.getZ(i)]);
  expect(signedVolume(mesh.positions,mesh.indices)).toBeCloseTo(signedVolume(oracle,Array.from(index.array)),12);
  expect(signedVolume(mesh.positions,mesh.indices)).toBeCloseTo(vector.volume,12);
  const incidence=new Map<string,number>();
  for(let i=0;i<mesh.indices.length;i+=3){const ids=mesh.indices.slice(i,i+3);for(let j=0;j<3;j++){const edge=[ids[j],ids[(j+1)%3]].sort((a,b)=>a-b).join(":");incidence.set(edge,(incidence.get(edge)??0)+1);}}
  expect([...incidence.values()].every(count=>count===2)).toBe(true);
});

test.each([
  ["out of directrix range","IFCLENGTHMEASURE(8.)","IFCLENGTHMEASURE(80.)"],
  ["reverse station order","IFCLENGTHMEASURE(8.)","IFCLENGTHMEASURE(1.)"],
  ["explicit lateral offset","IFCLENGTHMEASURE(2.),$,$,$","IFCLENGTHMEASURE(2.),1.,$,$"],
  ["mismatched basis curve","IFCLENGTHMEASURE(2.),$,$,$,#34","IFCLENGTHMEASURE(2.),$,$,$,#30"],
  ["nonhorizontal directrix","#33=IFCCARTESIANPOINT((25.,7.,2.))","#33=IFCCARTESIANPOINT((25.,7.,3.))"],
  ["inconsistent section profile","(#31,#31)","(#31,#12)"],
])("declines %s with a scoped native geometry finding",async(_case,from,to)=>{
  const source=await makeStraightSectionedSolid();
  expect(source).toContain(from);
  const result=await render(source.replace(from,to));
  expect(result.artifact).toHaveLength(0);
  expect(result.diagnostics.some((entry:{code:string;entityIds:bigint[]})=>entry.code==="geometry.sectioned-solid"&&entry.entityIds.includes(BigInt(vector.item)))).toBe(true);
});

test("straight section retains rotated local placement and native millimetre units",async()=>{
  const base=await makeStraightSectionedSolid();
  const source=base
    .replace("#6=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.)","#6=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.)")
    .replace("#9=IFCLOCALPLACEMENT($,#4);","#9=IFCLOCALPLACEMENT($,#42);")
    .replace("ENDSEC;\nEND-ISO-10303-21;","#40=IFCCARTESIANPOINT((100.,-30.,10.));\n#41=IFCDIRECTION((0.,1.,0.));\n#42=IFCAXIS2PLACEMENT3D(#40,#2,#41);\nENDSEC;\nEND-ISO-10303-21;");
  expect(source).toContain("#42=IFCAXIS2PLACEMENT3D");
  const result=await render(source);
  expect(result.diagnostics).toEqual([]);
  const mesh=result.artifact[0],positions:number[][]=mesh.positions;
  const expected=[[0.091,-0.023,0.011],[0.095,-0.017,0.013]];
  for(let axis=0;axis<3;axis++){
    const values=positions.map(row=>row[axis]!);
    expect(Math.min(...values)).toBeCloseTo(expected[0]![axis]!,14);
    expect(Math.max(...values)).toBeCloseTo(expected[1]![axis]!,14);
  }
  expect(signedVolume(positions,mesh.indices)).toBeCloseTo(48e-9,15);
});
