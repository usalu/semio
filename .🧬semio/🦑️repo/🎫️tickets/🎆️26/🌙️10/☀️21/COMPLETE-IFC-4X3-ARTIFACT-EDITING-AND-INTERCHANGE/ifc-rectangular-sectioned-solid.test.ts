/** 🧊 Verifies a native variable rectangular sweep against an independent integrated section volume. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {Box3,Triangle,Vector3} from "three";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {makeRectangularSectionedSolid} from "./ifc-rectangular-sectioned-solid-fixture.ts";
import vector from "./ifc-rectangular-sectioned-solid.json";

const {parseIfc4x3Step}=await import(pathToFileURL(resolve(root,"🚪️io/step.ts")).href);
const {extractIfc4x3Triangles}=await import(pathToFileURL(resolve(root,"🚪️io/geometry.ts")).href);
const render=async(source:string)=>extractIfc4x3Triangles(await parseIfc4x3Step(source));

test("native variable rectangular sections form a closed exact piecewise linear sweep",async()=>{
  const artifact=await render(await makeRectangularSectionedSolid());
  expect(artifact.diagnostics).toEqual([]);
  const mesh=artifact.artifact[0]!;
  expect([mesh.productId,mesh.entityId]).toEqual([BigInt(vector.product),BigInt(vector.item)]);
  expect(mesh.positions).toHaveLength(vector.vertices);
  expect(mesh.indices).toHaveLength(vector.triangles*3);
  const vertices=mesh.positions.map((p:[number,number,number])=>new Vector3(...p));
  const bounds=new Box3().setFromPoints(vertices);
  expect([bounds.min.toArray(),bounds.max.toArray()]).toEqual(vector.bounds);
  for(let i=0;i<vector.stations.length;i++){
    const section=vertices.filter((point:Vector3)=>point.x===5+vector.stations[i]!);
    expect(section).toHaveLength(4);
    const box=new Box3().setFromPoints(section);
    const [width,height]=vector.dimensions[i]!;
    const [x,y]=vector.centers[i]!;
    expect(box.getSize(new Vector3()).toArray()).toEqual([0,width,height]);
    expect(box.getCenter(new Vector3()).toArray()).toEqual([5+vector.stations[i]!,7+x!,2+y!]);
  }
  let volume=0;
  const triangle=new Triangle();
  const edges=new Map<string,number>();
  for(let i=0;i<mesh.indices.length;i+=3){
    const face=mesh.indices.slice(i,i+3);
    triangle.set(vertices[face[0]!]!,vertices[face[1]!]!,vertices[face[2]!]!);
    expect(triangle.getArea()).toBeGreaterThan(0);
    volume+=triangle.a.dot(triangle.b.clone().cross(triangle.c))/6;
    for(let edge=0;edge<3;edge++){
      const a=face[edge]!,b=face[(edge+1)%3]!,key=[Math.min(a,b),Math.max(a,b)].join(":");
      edges.set(key,(edges.get(key)??0)+(a<b?1:-1));
    }
  }
  expect([...edges.values()].every(value=>value===0)).toBe(true);
  let oracle=0;
  for(let i=1;i<vector.stations.length;i++){
    const [a,b]=vector.dimensions[i-1]!,[c,d]=vector.dimensions[i]!;
    const interval=vector.stations[i]!-vector.stations[i-1]!;
    oracle+=interval*(a!*b!+(a!+c!)*(b!+d!)+c!*d!)/6;
  }
  expect(volume).toBeCloseTo(oracle,10);
  expect(volume).toBeCloseTo(vector.volume,10);
});

test.each([
  ["a collapsed profile", "#62=IFCRECTANGLEPROFILEDEF(.AREA.,$,$,6.,2.)", "#62=IFCRECTANGLEPROFILEDEF(.AREA.,$,$,0.,2.)"],
  ["a mixed profile type", "(#60,#61,#62)", "(#60,#31,#62)"],
  ["an authored profile rotation", "IFCAXIS2PLACEMENT2D(#66,$)", "IFCAXIS2PLACEMENT2D(#66,#2)"],
  ["a repeated interior station", "IFCLENGTHMEASURE(8.),$,$,$,#34);\n#81", "IFCLENGTHMEASURE(2.),$,$,$,#34);\n#81"],
  ["an explicit longitudinal offset", "IFCLENGTHMEASURE(8.),$,$,$,#34);\n#81", "IFCLENGTHMEASURE(8.),$,$,0.,#34);\n#81"],
])("declines %s without publishing a partial mesh",async(_case,from,to)=>{
  const source=await makeRectangularSectionedSolid();
  expect(source).toContain(from);
  const artifact=await render(source.replace(from,to));
  expect(artifact.artifact).toHaveLength(0);
  expect(artifact.diagnostics.some((entry:{code:string;entityIds:bigint[]})=>entry.code==="geometry.sectioned-solid"&&entry.entityIds.includes(BigInt(vector.item)))).toBe(true);
});
