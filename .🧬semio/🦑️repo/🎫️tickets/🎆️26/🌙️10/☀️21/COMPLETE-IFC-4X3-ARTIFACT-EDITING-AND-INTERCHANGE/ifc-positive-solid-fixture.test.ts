/** 🧪 Verifies a closed positive-sided textured type without publishing a style. */
import {expect,test} from "bun:test";
import {createRequire} from "node:module";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {Triangle,Vector2,Vector3} from "three";
import {makePositiveSolidFixture} from "./ifc-positive-solid-fixture.ts";
import {certifyIfcConvexOutward} from "./ifc-convex-outward.ts";
import {assertWebIfcIntegrityV1} from "./native-source-webifc-integrity.ts";
import vector from "./ifc-positive-solid-fixture.json";
import schema from "./ifc-positive-solid-fixture.schema.json";
import lock from "./ifc-webifc-oracle-lock.json";

const io="../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io";
const {parseIfc4x3Step}=await import(io+"/step.ts");
const {previewIfc4x3Type}=await import(io+"/type-preview.ts");
const {composeIfc4x3Texture}=await import(io+"/texture-compose.ts");

test("schema, exact closed source, unique type ownership and native preview",async()=>{
 const Ajv=(await import("ajv/dist/2020")).default;
 expect(new Ajv({strict:false}).validate(schema,vector)).toBe(true);
 const source=await makePositiveSolidFixture(),proof=await certifyIfcConvexOutward(source,48n);
 expect(createHash("sha256").update(source).digest("hex")).toBe("faa36c0e2fc0c6b863a27b26272a2aea7f391fa51eb8a834c94c0b2af23e3583");
 expect(proof).toMatchObject({admitted:true,vertices:8,triangles:12,facets:6});
 const snapshot=await parseIfc4x3Step(source);
 const direct=(value:any,target:bigint):boolean=>value?.kind==="reference"?value.value===target:value?.kind==="aggregate"?value.value.some((v:any)=>direct(v,target)):false;
 const owners=(id:bigint)=>snapshot.entities.filter((e:any)=>e.args.some((v:any)=>direct(v,id))).map((e:any)=>e.id);
 expect(owners(44n)).toEqual([43n]);
 expect(owners(46n)).toEqual([44n]);
 const preview=await previewIfc4x3Type(snapshot,43n);
 expect(preview.artifact?.length).toBe(1);
 const mesh=preview.artifact![0]!;
 expect(mesh.entityId).toBe(48n);expect(mesh.indices).toEqual(vector.triangles.flat());
 expect(mesh.mappingOrigin).toEqual([1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1]);
 expect((await composeIfc4x3Texture(snapshot,48n,51n)).artifact).toBeUndefined();
});
test("WebIFC independently checks authored closed cube, texture associations and frame",async()=>{
 const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");
 for(const name of Object.keys(lock.files))assertWebIfcIntegrityV1(name,await readFile(resolve(pkg,name)));
 const {IfcAPI}=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js"));
 const api=new IfcAPI();await api.Init();let model:number|undefined;
 try{
  model=api.OpenModel(new TextEncoder().encode(await makePositiveSolidFixture()));
  expect(api.GetModelSchema(model)).toBe("IFC4X3_ADD2");
  const raw=(id:number)=>api.GetRawLineData(model,id).arguments,n=(v:{value:string|number})=>Number(v.value);
  const type=raw(43),map=raw(44),placement=raw(45),shape=raw(46),origin=raw(47),face=raw(48),coords=raw(49)[0];
  const styled=raw(50),mapping=raw(51),style=raw(52),uv=raw(53)[0],styleTextures=raw(55),texture=raw(57);
  expect(type[6].map(n)).toEqual([44]);expect([n(map[0]),n(map[1])]).toEqual([45,46]);
  expect(n(placement[0])).toBe(47);expect(placement[1]).toBeNull();expect(placement[2]).toBeNull();expect(origin[0].map(n)).toEqual([0,0,0]);
  expect(shape[3].map(n)).toEqual([48]);expect(face[2].value).toBe(true);
  expect(face[4]).toBeNull();
  expect(coords.map((r:any[])=>r.map(n))).toEqual(vector.points);
  expect(face[3].map((r:any[])=>r.map((v:any)=>n(v)-1))).toEqual(vector.triangles);
  expect(n(styled[0])).toBe(48);expect(styled[1].map(n)).toEqual([52]);
  expect(style[1].value).toBe("POSITIVE");expect(style[2].map(n)).toContain(55);
  expect(styleTextures[0].map(n)).toEqual([57]);expect(mapping[0].map(n)).toEqual([57]);
  expect([n(mapping[1]),n(mapping[2])]).toEqual([48,53]);
  expect(uv.map((r:any[])=>r.map(n))).toEqual(vector.uv);
  expect(mapping[3].map((r:any[])=>r.map(n))).toEqual(vector.uvIndices);
  expect(texture[3]).toBeNull();expect([n(texture[5]),n(texture[6]),n(texture[7])]).toEqual([2,2,4]);
  expect(texture[8].map((v:any)=>v.value)).toEqual(vector.pixels);
 }finally{if(model!==undefined)api.CloseModel(model);api.Dispose();}
});
test("Three.js observes outward faces and independent UV corner association",()=>{
 const points=vector.points.map(p=>new Vector3(...p as [number,number,number]));
 for(let i=0;i<vector.triangles.length;i++){
  const row=vector.triangles[i]!,[a,b,c]=row.map(index=>points[index]!);
  const normal=new Triangle(a,b,c).getNormal(new Vector3()),centroid=a.clone().add(b).add(c).divideScalar(3);
  expect(normal.dot(centroid)).toBeGreaterThan(0);
  expect(points.every(point=>normal.dot(point.clone().sub(a))<=0)).toBe(true);
  if(i%2===0){const next=vector.triangles[i+1]!;for(const [corner,vertex] of row.entries()){const other=next.indexOf(vertex);if(other<0)continue;const uv=vector.uv[vector.uvIndices[i]![corner]!-1]!,uvOther=vector.uv[vector.uvIndices[i+1]![other]!-1]!;expect(new Vector2(...uv as [number,number]).equals(new Vector2(...uvOther as [number,number]))).toBe(true);}}
 }
});

test("changed closure or source winding invalidates the source certificate",async()=>{
 const source=await makePositiveSolidFixture();
 const open=source.replace(".T.,((1,3,2)",".F.,((1,3,2)");
 const inverted=source.replace("((1,3,2),(1,4,3)","((1,2,3),(1,4,3)");
 expect(open).not.toEqual(source);expect(inverted).not.toEqual(source);
 expect((await certifyIfcConvexOutward(open,48n)).admitted).toBe(false);
 expect((await certifyIfcConvexOutward(inverted,48n)).admitted).toBe(false);
});
