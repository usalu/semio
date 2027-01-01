/** 🧪 Checks exact source-based regular rectangle witnesses against Three.js. */
import {test,expect} from "bun:test";
import {resolve} from "node:path";
import {createHash} from "node:crypto";
import Ajv from "ajv";
import {Vector3,Vector4} from "three";
import {NURBSSurface} from "three/addons/curves/NURBSSurface.js";
import {certifyAuthoredRectangle} from "./ifc-authored-rectangle.ts";
import cases from "./ifc-authored-rectangle-cases.json";
import schema from "./ifc-authored-rectangle.schema.json";
test("two distinct authored rectangles have exact positive fixed-axis derivative and separation",async()=>{
 expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
 for(const row of cases.fixtures){
  const source=await Bun.file(resolve(import.meta.dirname,row.file)).text(),proof=await certifyAuthoredRectangle(source,{face:BigInt(row.face),axis:cases.axis,transverse:cases.transverse});
  expect(String(proof.status)).toBe(cases.status);expect(proof.sourceSha256).toBe(createHash("sha256").update(source).digest("hex"));expect(proof.surface).toBe(BigInt(row.surface));expect(proof.derivativeMin).toBe(row.derivativeMin);expect(proof.separationMin).toBe(row.separationMin);expect(proof.denominator).toBe(cases.denominator);
  const net=row.controls.map(p=>[new Vector4(p[0]!,p[1]!,p[2]!,1),new Vector4(p[0]!,p[1]!+row.width,p[2]!,1)]),surface=new NURBSSurface(3,1,[0,0,0,0,1,1,1,1],[0,0,1,1],net);
  for(let i=0;i<8;i++)for(let j=0;j<8;j++){const a=new Vector3(),u=new Vector3(),v=new Vector3();surface.getPoint(i/8,j/8,a);surface.getPoint((i+1)/8,j/8,u);surface.getPoint(i/8,(j+1)/8,v);expect(u.z).toBeGreaterThan(a.z);expect(v.y).toBeGreaterThan(a.y);expect(u.sub(a).cross(v.sub(a)).length()).toBeGreaterThan(0)}
 }
});
test("folded, zero-separation, cross-coupled and bad orientation forms fail closed",async()=>{
 const source=await Bun.file(resolve(import.meta.dirname,"ifc-authored-rectangle-second.ifc")).text();
 for(const [a,b] of [
  ["#105=IFCCARTESIANPOINT((1.4,2.,0.4));","#105=IFCCARTESIANPOINT((1.4,2.,-0.8));"],
  ["#102=IFCCARTESIANPOINT((1.,5.,-1.));","#102=IFCCARTESIANPOINT((1.,2.,-1.));"],
  ["#104=IFCCARTESIANPOINT((1.4,5.,-0.3));","#104=IFCCARTESIANPOINT((1.4,5.,-0.2));"],
  ["#172=IFCADVANCEDFACE((#171),#173,.F.);","#172=IFCADVANCEDFACE((#171),#173,.T.);"],
  ["#150=IFCEDGECURVE(#120,#121,#140,.T.);","#124=IFCVERTEXPOINT(#102);\n#150=IFCEDGECURVE(#120,#124,#140,.T.);"],
  ["#105=IFCCARTESIANPOINT((1.4,2.,0.4));","/*\n#105=IFCCARTESIANPOINT((1.4,2.,0.4));\n*/\n#105=IFCCARTESIANPOINT((1.4,2.,-0.8)); /* trailing */"],
 ]){const changed=source.replace(a!,b!);expect(changed).not.toBe(source);await expect(certifyAuthoredRectangle(changed,{face:172n,axis:2,transverse:1})).rejects.toThrow()}
 await expect(certifyAuthoredRectangle(source,{face:172n,axis:2,transverse:2})).rejects.toThrow();
 const c=new AbortController();let calls=0;await expect(certifyAuthoredRectangle(source,{face:172n,axis:2,transverse:1,signal:c.signal,progress:()=>{calls++;c.abort()}})).rejects.toThrow();expect(calls).toBe(1);
});

test("unsupported authentic sources and excessive input never gain rectangle authority",async()=>{
 const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official");
 for(const [name,face] of [["cube-advanced-brep.ifc",131n],["basin-advanced-brep.ifc",565n]] as const){const text=await Bun.file(resolve(root,name)).text();await expect(certifyAuthoredRectangle(text,{face,axis:2,transverse:1})).rejects.toThrow()}
 await expect(certifyAuthoredRectangle(" ".repeat(65537),{face:1n,axis:2,transverse:1})).rejects.toThrow("rectangle.limit");
});
