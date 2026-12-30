/** 🏗️ Verifies the original IFC4.3 gradient section as an indexed, closed preview mesh. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {Triangle,Vector3} from "three";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import "./ifc-section-gradient-mesh-preload.ts";
const {parseIfc4x3Step}=await import(pathToFileURL(resolve(root,"🚪️io/step.ts")).href);
const {extractIfc4x3Triangles}=await import(pathToFileURL(resolve(root,"🚪️io/geometry.ts")).href);
const source=await Bun.file(resolve(root,"🧪️fixtures/official/sectioned-solid-horizontal.ifc")).text();
test("official compound section follows analytic native endpoint frames and closes",async()=>{
  const artifact=await extractIfc4x3Triangles(await parseIfc4x3Step(source));
  const mesh=artifact.artifact.find((item:{entityId:bigint})=>item.entityId===116n);
  expect(mesh?.productId).toBe(107n);
  expect(mesh.positions.length).toBeGreaterThan(24);
  expect(mesh.positions.length).toBeLessThan(4000);
  expect(mesh.indices.length/3).toBe(2*mesh.positions.length-4);
  const corners=mesh.positions.map((row:[number,number,number])=>new Vector3(...row));
  const first=new Vector3(299.9998500001125,-4,149.7000001499999);
  const last=new Vector3(597.6559158621,-21.2928733412,149.5444443395);
  expect(corners[0]!.distanceTo(first)).toBeLessThan(1e-8);
  expect(corners.at(-4)!.distanceTo(last)).toBeLessThan(1e-8);
  const edges=new Map<string,number>(),triangle=new Triangle();
  let total=0;
  for(let i=0;i<mesh.indices.length;i+=3){
    const indices=mesh.indices.slice(i,i+3);
    triangle.set(corners[indices[0]!]!,corners[indices[1]!]!,corners[indices[2]!]!);
    expect(triangle.getArea()).toBeGreaterThan(0);
    total+=triangle.a.dot(triangle.b.clone().cross(triangle.c))/6;
    for(let j=0;j<3;j++){
      const a=indices[j]!,b=indices[(j+1)%3]!,key=[Math.min(a,b),Math.max(a,b)].join(":");
      edges.set(key,(edges.get(key)??0)+(a<b?1:-1));
    }
  }
  expect([...edges.values()].every(edge=>edge===0)).toBe(true);
  expect(total).toBeGreaterThan(2600);
  expect(total).toBeLessThan(2800);
  expect(artifact.diagnostics.filter((entry:{code:string;entityIds:bigint[]})=>entry.entityIds.includes(116n))).toEqual([]);
});

test("curved section refuses a station outside the native gradient length",async()=>{
  const input=source.replace("IFCLENGTHMEASURE(600.), $, $, $, #79","IFCLENGTHMEASURE(1600.), $, $, $, #79");
  expect(input).not.toBe(source);
  const artifact=await extractIfc4x3Triangles(await parseIfc4x3Step(input));
  expect(artifact.artifact.some((item:{entityId:bigint})=>item.entityId===116n)).toBe(false);
  expect(artifact.diagnostics.some((entry:{code:string;entityIds:bigint[]})=>entry.code==="geometry.sectioned-solid"&&entry.entityIds.includes(116n))).toBe(true);
});
