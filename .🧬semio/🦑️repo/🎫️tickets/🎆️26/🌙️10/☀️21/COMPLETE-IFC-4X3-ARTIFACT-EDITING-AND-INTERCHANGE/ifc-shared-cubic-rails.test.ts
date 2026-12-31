/** 🧪 Independently checks paired cubic surface boundaries, without admitting edge trims. */
import {test,expect} from "bun:test";
import {createHash} from "node:crypto";
import {resolve} from "node:path";
import Ajv from "ajv";
import {CubicBezierCurve3,Vector3} from "three";
import {parseIfc4x3Step} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import {admitIfcCubicLinearSurface} from "./ifc-cubic-linear-surface.ts";
import {readSharedCubicRails} from "./ifc-shared-cubic-rails.ts";
import cases from "./ifc-shared-cubic-rails-cases.json";
import schema from "./ifc-shared-cubic-rails.schema.json";
const source=await Bun.file(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/cube-advanced-brep.ifc")).text();
test("four pairs have identical authored cubic surface boundaries but are not straight edge trims",async()=>{
 expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
 expect(createHash("sha256").update(source).digest("hex")).toBe(cases.source);
 const graph=new Map((await parseIfc4x3Step(source)).entities.map(e=>[e.id,e]));
 const rails=await readSharedCubicRails(source,{});expect(rails).toHaveLength(4);
 for(const [index,rail] of rails.entries()){
  const vector=cases.rails[index]!;expect(rail.status).toBe("surface-boundary-only");expect(rail.edge).toBe(vector.edge);
  expect(rail.cross.some(x=>x!=="0")).toBe(true);expect(rail.bound.coordinateNumerators).toEqual(vector.boundNumerators.map(String));expect(rail.bound.denominator).toBe("40000000000000000");expect(rail.bound.l1Numerator).toBe("20");expect(rail.bound.belowContextPrecision).toBe(true);
  const cubic=new CubicBezierCurve3(...rail.controls.map(p=>new Vector3(...p)) as [Vector3,Vector3,Vector3,Vector3]);
  const surfaces=vector.surfaces.map(id=>admitIfcCubicLinearSurface(id=>graph.get(id),BigInt(id)));
  for(let i=0;i<=32;i++){const t=i/32,expected=cubic.getPoint(t),actual=new Vector3(...rail.sample(t));expect(actual.distanceTo(expected)).toBeLessThan(1e-14);
   for(let j=0;j<2;j++){const surface=surfaces[j]!,u=surface.domain.u[0]+t*(surface.domain.u[1]-surface.domain.u[0]),v=surface.domain.v[vector.columns[j]!]!,sample=new Vector3(...surface.sample(u,v));expect(sample.distanceTo(expected)).toBeLessThan(1e-14)}}
 }
});
test("altered input, bounds and cancellation refuse all output",async()=>{
 await expect(readSharedCubicRails(source+" ",{})).rejects.toThrow("rails.source-digest");
 await expect(readSharedCubicRails(source,{maxBytes:1})).rejects.toThrow("rails.source-limit");
 const cancelled=new AbortController();cancelled.abort();await expect(readSharedCubicRails(source,{signal:cancelled.signal})).rejects.toThrow();
 const mid=new AbortController();let count=0;await expect(readSharedCubicRails(source,{signal:mid.signal,progress:()=>{count++;mid.abort()}})).rejects.toThrow();expect(count).toBe(1);
 const rails=await readSharedCubicRails(source,{});for(const n of [-0.1,1.1,NaN])expect(()=>rails[0]!.sample(n)).toThrow();
});
