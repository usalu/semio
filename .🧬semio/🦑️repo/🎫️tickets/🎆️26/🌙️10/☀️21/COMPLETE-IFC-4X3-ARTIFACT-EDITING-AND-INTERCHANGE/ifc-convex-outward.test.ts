/** 🧪 Exercises exact convex outward admission and authentic source refusal. */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {certifyConvexOutward,certifyIfcConvexOutward} from "./ifc-convex-outward.ts";
import vectors from "./ifc-convex-outward-cases.json";
import schema from "./ifc-convex-outward.schema.json";

test("schema-first exact convex orientation and negative adversaries",async()=>{
 const Ajv=(await import("ajv/dist/2020")).default;
 expect(new Ajv({strict:false}).validate(schema,vectors)).toBe(true);
 for(const entry of vectors.cases){
  const result=await certifyConvexOutward(entry.points,entry.triangles);
  expect(result.admitted).toBe(entry.admitted);
 }
});
test("source-linked official boiler refuses duplicate used geometric positions",async()=>{
 const path="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/tessellation-with-pixel-texture.ifc";
 const bytes=await Bun.file(path).bytes();
 expect(createHash("sha256").update(bytes).digest("hex")).toBe("522788afc44ba467730e2b8b521d4baa334df299598a6595ffd430c16a0f7e5e");
 const result=await certifyIfcConvexOutward(new TextDecoder().decode(bytes),48n);
 expect(result.admitted).toBe(false);expect(result.reason).toBe("duplicate-vertex");
});
test("nonfinite, excessive numeric range and cancellation refuse",async()=>{
 const {points,triangles}=vectors.cases[0]!;
 for(const replacement of [NaN,Infinity,Number.MIN_VALUE,2**40]){
  const copy=points.map(row=>[...row]);copy[0]![0]=replacement;
  expect((await certifyConvexOutward(copy,triangles)).admitted).toBe(false);
 }
 const controller=new AbortController();controller.abort();
 await expect(certifyConvexOutward(points,triangles,{signal:controller.signal})).rejects.toBeDefined();
});

test("Three.js observes outward half-spaces for admitted meshes and reversed controls",async()=>{
 const {Vector3,Triangle}=await import("three");
 for(const entry of vectors.cases.filter(row=>row.admitted)){
  const points=entry.points.map(row=>new Vector3(...row as [number,number,number]));
  for(const ids of entry.triangles){
   const [a,b,c]=ids.map(i=>points[i]!),normal=new Triangle(a,b,c).getNormal(new Vector3());
   expect(points.every(point=>normal.dot(point.clone().sub(a))<=0)).toBe(true);
   expect(points.some(point=>normal.dot(point.clone().sub(a))<0)).toBe(true);
  }
  const reversed=entry.triangles.map(([a,b,c])=>[a,c,b]);
  expect((await certifyConvexOutward(entry.points,reversed)).admitted).toBe(false);
 }
});
test("integrity-pinned WebIFC independently observes authored boiler duplicate positions and triangle records",async()=>{
 const {createRequire}=await import("node:module"),{resolve}=await import("node:path"),{readFile}=await import("node:fs/promises");
 const {assertWebIfcIntegrityV1}=await import("./native-source-webifc-integrity.ts");
 const {default:lock}=await import("./ifc-webifc-oracle-lock.json");
 const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");
 for(const name of Object.keys(lock.files))assertWebIfcIntegrityV1(name,await readFile(resolve(pkg,name)));
 const {IfcAPI}=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js"));
 const api=new IfcAPI();await api.Init();let model:number|undefined;
 try{
  const path="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/tessellation-with-pixel-texture.ifc";
  model=api.OpenModel(await Bun.file(path).bytes());
  expect(api.GetModelSchema(model)).toBe("IFC4X3_ADD2");
  const f=api.GetRawLineData(model,48).arguments,c=api.GetRawLineData(model,49).arguments[0];
  const n=(v:{value:string|number})=>Number(v.value),positions=c.map((row:any[])=>row.map(n)),indices=f[3].map((row:any[])=>row.map(n));
  expect(positions.length).toBe(70);expect(indices.length).toBe(64);
  expect(positions[2]).toEqual(positions[36]);expect(positions[3]).toEqual(positions[37]);
  expect(new Set(indices.flat()).size).toBe(70);
 }finally{if(model!==undefined)api.CloseModel(model);api.Dispose();}
});

test("source certificate retains exact STEP decimals that collapse in binary64",async()=>{
 const {makePnTextureFixture}=await import("./ifc-texture-pn-fixture.ts");
 let source=await makePnTextureFixture(false);
 source=source.replace(/^#49\s*=.*;$/mu,"#49=IFCCARTESIANPOINTLIST3D(((1.,0.,0.),(1.0000000000000001,0.,0.),(1.,1.,0.),(1.,0.,1.)),$);");
 source=source.replace(/^#48\s*=.*;$/mu,"#48=IFCTRIANGULATEDFACESET(#49,$,.T.,((1,3,2),(1,2,4),(1,4,3),(2,3,4)),$);");
 const exact=await certifyIfcConvexOutward(source,48n);
 expect(exact.admitted).toBe(true);
 const binary=[[1,0,0],[1.0000000000000001,0,0],[1,1,0],[1,0,1]];
 expect((await certifyConvexOutward(binary,[[0,2,1],[0,1,3],[0,3,2],[1,2,3]])).admitted).toBe(false);
});
test("progress cancellation interrupts bounded facet work",async()=>{
 const cube=vectors.cases.find(row=>row.name==="six coplanar triangulated cube facets")!;
 const controller=new AbortController();let events=0;
 await expect(certifyConvexOutward(cube.points,cube.triangles,{signal:controller.signal,progress:()=>{events++;controller.abort();}})).rejects.toBeDefined();
 expect(events).toBeGreaterThan(0);
});

test("reflected coordinates require independently reversed source winding",async()=>{
 const {points,triangles}=vectors.cases[0]!,reflected=points.map(([x,y,z])=>[-x!,y!,z!]);
 expect((await certifyConvexOutward(reflected,triangles)).admitted).toBe(false);
 expect((await certifyConvexOutward(reflected,triangles.map(([a,b,c])=>[a!,c!,b!]))).admitted).toBe(true);
});
test("progress failures propagate to the caller",async()=>{
 const cube=vectors.cases.find(row=>row.name==="six coplanar triangulated cube facets")!,failure=new Error("caller progress failed");
 await expect(certifyConvexOutward(cube.points,cube.triangles,{progress:()=>{throw failure;}})).rejects.toBe(failure);
});

test("source scan propagates progress callback failures",async()=>{
 const {makePnTextureFixture}=await import("./ifc-texture-pn-fixture.ts"),failure=new Error("source progress failed");
 await expect(certifyIfcConvexOutward(await makePnTextureFixture(),48n,{progress:()=>{throw failure;}})).rejects.toBe(failure);
});
