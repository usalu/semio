/** 🧪 Compares a fully bounded open-face diagnostic with independent Three.js geometry. */
import {test,expect} from "bun:test";
import {resolve} from "node:path";
import Ajv from "ajv";
import {CubicBezierCurve3,Triangle,Vector3,Vector4} from "three";
import {NURBSSurface} from "three/addons/curves/NURBSSurface.js";
import {readDiagnosticAuthoredFace,verifyDiagnosticFaceBoundary} from "./ifc-authored-open-face.ts";
import {parseIfc4x3Step} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import cases from "./ifc-authored-open-face-case.json";
import schema from "./ifc-authored-open-face.schema.json";
const source=await Bun.file(resolve(import.meta.dirname,"ifc-authored-cubic-edge.ifc")).text();
test("complete source face boundary yields the expected oriented open-face diagnostic",async()=>{
 expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
 const mesh=await readDiagnosticAuthoredFace(source,{segments:cases.segments});expect(String(mesh.status)).toBe(cases.status);expect(mesh.vertices).toHaveLength(cases.vertexCount);expect(mesh.normals).toHaveLength(cases.vertexCount);expect(mesh.triangles).toHaveLength(cases.triangleCount);
 const rows=[[[0,0,0],[0,1,0]],[[.2,0,.3],[.2,1,.3]],[[.2,0,.7],[.2,1,.7]],[[0,0,1],[0,1,1]]],net=rows.map(row=>row.map(p=>new Vector4(...p as [number,number,number],1))),surface=new NURBSSurface(3,1,[0,0,0,0,1,1,1,1],[0,0,1,1],net),curve=new CubicBezierCurve3(...rows.map(row=>new Vector3(...row[0] as [number,number,number])) as [Vector3,Vector3,Vector3,Vector3]);
 const n=cases.segments;for(let i=0;i<=n;i++)for(let j=0;j<=n;j++){const index=i*(n+1)+j,expected=new Vector3();surface.getPoint(i/n,j/n,expected);expect(new Vector3(...mesh.vertices[index]!).distanceTo(expected)).toBeLessThan(1e-14);const tangent=curve.getTangent(i/n),normal=new Vector3(0,1,0).cross(tangent).normalize();expect(new Vector3(...mesh.normals[index]!).dot(normal)).toBeGreaterThan(.99999999)}
 for(const ids of mesh.triangles){const [a,b,c]=ids.map(i=>new Vector3(...mesh.vertices[i]!)),triangle=new Triangle(a,b,c);expect(triangle.getArea()).toBeGreaterThan(0);const normal=triangle.getNormal(new Vector3()),declared=new Vector3(...mesh.normals[ids[0]]!);expect(normal.dot(declared)).toBeGreaterThan(.99)}
 expect(Object.isFrozen(mesh)).toBe(true);
});
test("unsupported sources, limits, and cancellation never publish a diagnostic",async()=>{
 for(const changed of [source+" ",source.replace("#63=IFCORIENTEDEDGE(*,*,#53,.F.);","#63=IFCORIENTEDEDGE(*,*,#53,.T.);")])await expect(readDiagnosticAuthoredFace(changed,{segments:8})).rejects.toThrow("face.source-digest");
 for(const segments of [0,33,1.5,NaN])await expect(readDiagnosticAuthoredFace(source,{segments})).rejects.toThrow("face.limit");
 const controller=new AbortController();let calls=0;await expect(readDiagnosticAuthoredFace(source,{segments:32,signal:controller.signal,progress:()=>{calls++;controller.abort()}})).rejects.toThrow();expect(calls).toBe(1);
 const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official");
 for(const f of ["cube-advanced-brep.ifc","basin-advanced-brep.ifc"]){const original=await Bun.file(resolve(root,f)).text();await expect(readDiagnosticAuthoredFace(original,{segments:8})).rejects.toThrow()}
});

test("boundary connectivity and transverse identity checks independently refuse adversaries",async()=>{
 const vectors=[
  ["#63=IFCORIENTEDEDGE(*,*,#53,.F.);","#63=IFCORIENTEDEDGE(*,*,#53,.T.);"],
  ["#50=IFCEDGECURVE(#20,#21,#40,.T.);","#50=IFCEDGECURVE(#21,#20,#40,.T.);"],
  ["#40=IFCPOLYLINE((#1,#2));","#40=IFCPOLYLINE((#1,#4));"],
  ["#23=IFCVERTEXPOINT(#8);","#23=IFCVERTEXPOINT(#7);"],
  ["#30=IFCBSPLINECURVEWITHKNOTS(3,(#1,#3,#5,#7)","#30=IFCBSPLINECURVEWITHKNOTS(3,(#1,#4,#5,#7)"],
 ];
 for(const [a,b] of vectors){const changed=source.replace(a!,b!);expect(changed).not.toBe(source);const snapshot=await parseIfc4x3Step(changed),graph=new Map(snapshot.entities.map(e=>[e.id,e]));expect(()=>verifyDiagnosticFaceBoundary(id=>graph.get(id))).toThrow()}
 const progress:number[]=[];const mesh=await readDiagnosticAuthoredFace(source,{segments:32,progress:done=>progress.push(done)});expect(mesh.vertices).toHaveLength(1089);expect(mesh.triangles).toHaveLength(2048);expect(progress.length).toBeGreaterThan(1);expect(progress.at(-1)).toBe(2113);
});
