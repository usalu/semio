/** 🧪 Cross-checks complete authored AdvancedBrep closure and exact outward box geometry. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import Ajv2020 from "ajv/dist/2020.js";
import schema from "./ifc-authored-closed-solid.schema.json";
import {Vector3,Triangle} from "three";
import {makeMappedAuthoredBox} from "./ifc-authored-box-mapped.ts";
import {certifyIfcAuthoredClosedSolid} from "./ifc-authored-closed-solid.ts";
import vector from "./ifc-authored-closed-solid-case.json";

test("the EXPRESS-checked mapped AdvancedBrep emits all authored faces as one closed box",async()=>{
 expect(new Ajv2020().validate(schema,vector)).toBe(true);
 const source=await makeMappedAuthoredBox();
 expect(new Bun.CryptoHasher("sha256").update(source).digest("hex")).toBe(vector.source);
 const mesh=await certifyIfcAuthoredClosedSolid(source,BigInt(vector.item));
 expect(mesh.vertices).toHaveLength(vector.vertices);
 expect(mesh.triangles).toHaveLength(vector.triangles);
 expect(mesh.faces).toHaveLength(vector.faces);
 expect(mesh.edges).toBe(vector.edges);
 let volume=0,area=0;
 const winding=new Map<string,number[]>();
 for(const ids of mesh.triangles){
  const [a,b,c]=ids.map(i=>new Vector3(...mesh.vertices[i]!)) as [Vector3,Vector3,Vector3];
  volume+=a.dot(b.clone().cross(c))/6;
  area+=new Triangle(a,b,c).getArea();
  for(let i=0;i<3;i++){
   const from=ids[i]!,to=ids[(i+1)%3]!,key=[from,to].sort((a,b)=>a-b).join(":");
   const seen=winding.get(key)??[];seen.push(from<to?1:-1);winding.set(key,seen);
  }
 }
 expect(volume).toBeCloseTo(vector.volume,12);
 expect(area).toBeCloseTo(vector.area,12);
 expect([...winding.values()].every(row=>row.sort().join(",")==="-1,1")).toBe(true);
});

test("curved controls, inconsistent face sense and missing shell faces give no solid",async()=>{
 const source=await makeMappedAuthoredBox();
 const edits=[
  source.replace(/^(#103=IFCCARTESIANPOINT\(\()1\./mu,(_,prefix:string)=>prefix+"1.0000000000000001"),
  source.replace("#700=IFCADVANCEDFACE((#605),#609,.T.);","#700=IFCADVANCEDFACE((#605),#609,.F.);"),
  source.replace("IFCCLOSEDSHELL((#172,#700,#701,#702,#703,#704))","IFCCLOSEDSHELL((#172,#700,#701,#702,#704))"),
 ];
 for(const changed of edits){
  expect(changed).not.toEqual(source);
  await expect(certifyIfcAuthoredClosedSolid(changed,BigInt(vector.item))).rejects.toThrow();
 }
 await expect(certifyIfcAuthoredClosedSolid(source,BigInt(vector.item),{signal:AbortSignal.abort("cancelled")})).rejects.toBe("cancelled");
});

test("the unchanged official curved cube remains unsupported by the rectangular solid proof",async()=>{
 const source=await Bun.file(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/cube-advanced-brep.ifc")).text();
 expect(new Bun.CryptoHasher("sha256").update(source).digest("hex")).toBe("c3c5b0e6f4d659cef6efe7725ff6023d22126e3c471601804b7462f166624161");
 await expect(certifyIfcAuthoredClosedSolid(source,180n)).rejects.toThrow("ifc.brep.closed-solid.");
});
