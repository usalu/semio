/** 🎛️ Proves native IFC4.3 bent reinforcing preview from authored 3D indexed segments. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
const {parseIfc4x3Step}=await import(pathToFileURL(resolve(root,"🚪️io/step.ts")).href);
const {extractIfc4x3Triangles}=await import(pathToFileURL(resolve(root,"🚪️io/geometry.ts")).href);
const {previewIfc4x3Type}=await import(pathToFileURL(resolve(root,"🚪️io/type-preview.ts")).href);
const source=await Bun.file(resolve(root,"🧪️fixtures/official/reinforcing-stirrup.ifc")).text();

test("original indexed stirrup renders a tube mesh on the native occurrence",async()=>{
  const geometry=await extractIfc4x3Triangles(await parseIfc4x3Step(source));
  const mesh=geometry.artifact.find((entry:{productId:bigint;entityId:bigint})=>entry.productId===221n&&entry.entityId===206n);
  expect(mesh).toBeDefined();
  expect(mesh.positions.length).toBeGreaterThan(100);
  expect(mesh.positions.length).toBeLessThan(50000);
  expect(mesh.positions.every((row:number[])=>row.every(Number.isFinite))).toBe(true);
  expect(geometry.diagnostics.some((entry:{code:string;entityIds:bigint[]})=>entry.code==="geometry.swept-preview"&&entry.entityIds.includes(221n))).toBe(true);
  const incidence=new Map<string,number>(),vertices=new Set<number>();
  for(let i=0;i<mesh.indices.length;i+=3){
    const triangle=mesh.indices.slice(i,i+3);
    triangle.forEach((value:number)=>vertices.add(value));
    for(let x=0;x<3;x++){
      const a=triangle[x]!,b=triangle[(x+1)%3]!,key=[Math.min(a,b),Math.max(a,b)].join(":");
      incidence.set(key,(incidence.get(key)??0)+(a<b?1:-1));
    }
  }
  expect([...incidence.values()].every(value=>value===0)).toBe(true);
  expect(vertices.size).toBe(mesh.positions.length);
});

test.each([
  ["a disconnected path","IFCLINEINDEX((4,5))","IFCLINEINDEX((3,5))"],
  ["a bore wider than the disk","IFCSWEPTDISKSOLID(#205,6.0,$,$,$)","IFCSWEPTDISKSOLID(#205,6.0,7.,$,$)"],
  ["a path curvature tighter than the tube","IFCSWEPTDISKSOLID(#205,6.0,$,$,$)","IFCSWEPTDISKSOLID(#205,49.0,$,$,$)"],
  ["an explicit trim","IFCSWEPTDISKSOLID(#205,6.0,$,$,$)","IFCSWEPTDISKSOLID(#205,6.0,$,0.,$)"],
])("native indexed sweep declines %s",async(_reason,before,after)=>{
  expect(source).toContain(before);
  const geometry=await extractIfc4x3Triangles(await parseIfc4x3Step(source.replace(before,after)));
  expect(geometry.artifact.some((entry:{entityId:bigint})=>entry.entityId===206n)).toBe(false);
  expect(geometry.diagnostics.some((entry:{code:string;entityIds:bigint[]})=>entry.code.startsWith("geometry.swept")&&entry.entityIds.includes(206n))).toBe(true);
});

test("original type uses the same authored mesh, metric envelope and outward cap orientation",async()=>{
  const snapshot=await parseIfc4x3Step(source);
  const type=await previewIfc4x3Type(snapshot,210n);
  expect(type.fidelity).toBe("partial");
  expect(type.diagnostics.some((entry:{code:string;entityIds:bigint[]})=>entry.code==="geometry.swept-preview"&&entry.entityIds.includes(210n))).toBe(true);
  const mesh=type.artifact?.find((entry:{entityId:bigint})=>entry.entityId===206n);
  expect(mesh).toBeDefined();
  const bounds=[0,1,2].map(axis=>[Math.min(...mesh.positions.map((row:number[])=>row[axis])),Math.max(...mesh.positions.map((row:number[])=>row[axis]))]);
  for(const [axis,low,high] of [[0,-.075,.075],[1,-.006,.018],[2,-.375,-.025]]){
    expect(Math.abs(bounds[axis]![0]!-low)).toBeLessThan(0.00005);
    expect(Math.abs(bounds[axis]![1]!-high)).toBeLessThan(0.00005);
  }
  const cap=mesh.indices.slice(0,3).map((index:number)=>mesh.positions[index]);
  for(const point of cap)expect(point[2]).toBeCloseTo(-.122,12);
  const [a,b,c]=cap;
  expect((b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0])).toBeLessThan(0);
});

test("cancelled or exhausted swept tessellations do not publish partial meshes",async()=>{
  const snapshot=await parseIfc4x3Step(source),abort=new AbortController();
  let passed=0;
  await expect(extractIfc4x3Triangles(snapshot,{signal:abort.signal,batchSize:32,progress({phase,completed}: {phase:string;completed:number}){
    if(phase==="swept-indexed"&&completed>=128){passed=completed;abort.abort();}
  }})).rejects.toMatchObject({code:"io.cancelled"});
  expect(passed).toBeGreaterThan(0);
  const refused=await extractIfc4x3Triangles(snapshot,{curveSampling:{relativeChordError:.00001,maxSegments:16}});
  expect(refused.artifact.some((entry:{entityId:bigint})=>entry.entityId===206n)).toBe(false);
  expect(refused.diagnostics.some((entry:{code:string;entityIds:bigint[]})=>entry.code==="geometry.accuracy"&&entry.entityIds.includes(206n))).toBe(true);
});

test("a mapped translation coarser than the visual tolerance does not produce a distorted surface",async()=>{
  const marker="#215= IFCCARTESIANPOINT((0.0,0.0,0.0));";
  expect(source).toContain(marker);
  const displaced=await parseIfc4x3Step(source.replace(marker,"#215= IFCCARTESIANPOINT((100000000000000.0,0.0,0.0));"));
  const geometry=await extractIfc4x3Triangles(displaced);
  expect(geometry.artifact.some((entry:{entityId:bigint})=>entry.entityId===206n)).toBe(false);
  expect(geometry.diagnostics.some((entry:{code:string;message:string;entityIds:bigint[]})=>entry.code==="geometry.swept-path"&&entry.entityIds.includes(221n)&&entry.message.includes("rounding"))).toBe(true);
  expect((await previewIfc4x3Type(displaced,210n)).artifact?.some((entry:{entityId:bigint})=>entry.entityId===206n)).toBe(true);
});

test("a locally ill-conditioned authored circle is not mixed with exact inserted points",async()=>{
  const derivative=source
    .replace(/^#204=.*;$/mu,"#204= IFCCARTESIANPOINTLIST3D(((10000000000000000.0,0.0,0.0),(10000000000000002.0,2.0,0.0),(10000000000000006.0,0.0,0.0)),$);")
    .replace(/^#205=.*;$/mu,"#205= IFCINDEXEDPOLYCURVE(#204,(IFCARCINDEX((1,2,3))),.F.);")
    .replace("IFCSWEPTDISKSOLID(#205,6.0,$,$,$)","IFCSWEPTDISKSOLID(#205,1.0,$,$,$)");
  const geometry=await extractIfc4x3Triangles(await parseIfc4x3Step(derivative));
  expect(geometry.artifact.some((entry:{entityId:bigint})=>entry.entityId===206n)).toBe(false);
  expect(geometry.diagnostics.some((entry:{code:string;message:string;entityIds:bigint[]})=>entry.code==="geometry.swept-path"&&entry.entityIds.includes(221n)&&entry.message.includes("rounding"))).toBe(true);
});
