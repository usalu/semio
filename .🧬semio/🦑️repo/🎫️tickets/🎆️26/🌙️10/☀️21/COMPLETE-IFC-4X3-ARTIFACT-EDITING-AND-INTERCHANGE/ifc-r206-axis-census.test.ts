import {test,expect} from "bun:test";
import {resolve} from "node:path";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const {parseIfc4x3Step}=await import(resolve(root,"🚪️io/step.ts"));
const {extractIfc4x3Triangles}=await import(resolve(root,"🚪️io/geometry.ts"));
test("all surviving beam diagnostics resolve to authored Axis Curve3D alongside a Body",async()=>{
 const source=await Bun.file(resolve(root,"🧪️fixtures/official/beam-parametric-cross-section.ifc")).text(),snapshot=await parseIfc4x3Step(source),out=await extractIfc4x3Triangles(snapshot),byId=new Map(snapshot.entities.map((e:any)=>[e.id,e]));
 expect(out.artifact).toHaveLength(18);expect(out.diagnostics).toHaveLength(18);
 for(const d of out.diagnostics){
  expect(d.code).toBe("geometry.unsupported-item");expect(d.entityIds).toHaveLength(2);
  const [productId,itemId]=d.entityIds,p:any=byId.get(productId),item:any=byId.get(itemId),shape:any=byId.get(p.args[6].value);
  expect(p.name).toBe("IFCBEAM");expect(shape.name).toBe("IFCPRODUCTDEFINITIONSHAPE");expect(item.name).toBe("IFCPOLYLINE");
  const reps=shape.args[2].value.map((v:any)=>byId.get(v.value));
  const axis=reps.find((r:any)=>r.args[1]?.value==="Axis"&&r.args[2]?.value==="Curve3D"&&r.args[3].value.some((v:any)=>v.value===itemId));
  expect(axis).toBeDefined();expect(reps.some((r:any)=>r.args[1]?.value==="Body"&&r.args[2]?.value==="SweptSolid")).toBe(true);
  expect(item.args[0].value).toHaveLength(2);expect(item.args[0].value.every((v:any)=>((byId.get(v.value) as any)?.name==="IFCCARTESIANPOINT"))).toBe(true);
 }
});
test("official mapped reinforcement repeats one unsupported curved directrix",async()=>{
 const source=await Bun.file(resolve(root,"🧪️fixtures/official/reinforcing-assembly.ifc")).text(),snapshot=await parseIfc4x3Step(source),out=await extractIfc4x3Triangles(snapshot);
 expect(out.artifact).toHaveLength(1);const errors=out.diagnostics.filter((d:any)=>d.code==="geometry.unsupported-product");
 expect(errors).toHaveLength(34);expect(errors.every((d:any)=>d.message.includes("geometry.swept-path"))).toBe(true);
 const byId=new Map(snapshot.entities.map((e:any)=>[e.id,e]));expect((byId.get(205n) as any).name).toBe("IFCINDEXEDPOLYCURVE");expect((byId.get(206n) as any).args[0].value).toBe(205n);
 for(const d of errors){const product:any=byId.get(d.entityIds[0]),shape:any=byId.get(product.args[6].value),rep:any=byId.get(shape.args[2].value[0].value),item:any=byId.get(rep.args[3].value[0].value);expect(product.name).toBe("IFCREINFORCINGBAR");expect(item.name).toBe("IFCMAPPEDITEM");expect(item.args[0].value).toBe(207n)}
 const map:any=byId.get(207n),mapped:any=byId.get(map.args[1].value);expect(mapped.args[3].value[0].value).toBe(206n);
});
