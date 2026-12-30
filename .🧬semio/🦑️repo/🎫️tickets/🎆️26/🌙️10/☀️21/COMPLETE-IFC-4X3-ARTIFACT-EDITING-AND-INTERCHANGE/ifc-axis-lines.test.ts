import {test,expect} from "bun:test";
import {Vector3} from "three";
import {resolve} from "node:path";
import {inspectAxisLines} from "./ifc-axis-lines.ts";
import cases from "./ifc-axis-lines-cases.json";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const {parseIfc4x3Step}=await import(resolve(root,"🚪️io/step.ts"));
const {extractIfc4x3Triangles}=await import(resolve(root,"🚪️io/geometry.ts"));
const fixture=async()=>parseIfc4x3Step(await Bun.file(resolve(root,"🧪️fixtures/official/beam-parametric-cross-section.ifc")).text());
test("18 authored world axes match independent Three unit and direction oracle",async()=>{
 const snapshot=await fixture(),before=structuredClone(snapshot),lines=await inspectAxisLines(snapshot),solid=await extractIfc4x3Triangles(snapshot);
 expect(lines.lines).toHaveLength(18);expect(lines.unsupported).toEqual([]);expect(solid.artifact).toHaveLength(18);expect(solid.diagnostics).toHaveLength(18);

 for(let i=0;i<18;i++){
  const group=i<9?0:1,n=i%9,row=cases[group]!,start=new Vector3(...row.start as [number,number,number]).addScaledVector(new Vector3(...row.step as [number,number,number]),n),end=start.clone().add(new Vector3(...row.direction as [number,number,number]).normalize().multiplyScalar(row.length)),line=lines.lines[i]!;
  expect(line.productId).toBe(BigInt(row.first+100*n));expect(line.representationId).toBe(line.productId+50n);expect(line.itemId).toBe(line.productId+51n);
  expect(new Vector3(...line.points[0]).distanceTo(start)).toBeLessThan(1e-10);
  expect(new Vector3(...line.points[1]).distanceTo(end)).toBeLessThan(1e-10);
  expect(new Vector3(...line.points[1]).distanceTo(new Vector3(...line.points[0]))).toBeCloseTo(row.length,10);
 }
 expect(snapshot).toEqual(before);
});
test("unsupported paths stay explicit and never become fake body meshes",async()=>{
 const snapshot=await fixture(),line=snapshot.entities.find((e:any)=>e.id===1051n)!;line.args[0].value.push(line.args[0].value[1]);
 const result=await inspectAxisLines(snapshot);expect(result.lines).toHaveLength(17);expect(result.unsupported).toContain(1051n);
});
test("cancellation and exhausted source grant stop extraction",async()=>{
 const snapshot=await fixture(),controller=new AbortController();let reached=false;
 await expect(inspectAxisLines(snapshot,{batchSize:1,signal:controller.signal,progress:(x:any)=>{if(x.phase==="axis-products"&&x.completed>0){reached=true;controller.abort()}}})).rejects.toThrow();expect(reached).toBe(true);
 await expect(inspectAxisLines(snapshot,{maxValues:1})).rejects.toThrow();
});

test("axis-only authoring remains separately observable without invented triangles",async()=>{
 const snapshot=await fixture(),byId=new Map(snapshot.entities.map((e:any)=>[e.id,e]));
 for(const p of snapshot.entities.filter((e:any)=>e.name==="IFCBEAM")){
  const shape:any=byId.get(p.args[6].value);shape.args[2].value=shape.args[2].value.filter((v:any)=>(byId.get(v.value) as any).args[1]?.value==="Axis");
 }
 const lines=await inspectAxisLines(snapshot),bodies=await extractIfc4x3Triangles(snapshot);
 expect(lines.lines).toHaveLength(18);expect(bodies.artifact).toHaveLength(0);expect(bodies.diagnostics.filter((d:any)=>d.code==="geometry.unsupported-item")).toHaveLength(18);
});
