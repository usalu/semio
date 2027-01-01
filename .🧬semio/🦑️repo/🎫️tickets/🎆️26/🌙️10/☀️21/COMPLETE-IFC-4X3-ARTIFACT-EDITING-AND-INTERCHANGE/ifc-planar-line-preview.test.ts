/** 🧪 Compares declared IFC line geometry, native certification and independent tessellation. */
import {test,expect} from "bun:test";
import {plugin} from "bun";
import {createRequire} from "node:module";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {planarLinePreview} from "./ifc-planar-line-preview.ts";
import {makePlanarLineFixture} from "./ifc-planar-line-fixture.ts";
import spec from "./ifc-planar-line-cases.json";
import shape from "./ifc-planar-convex-solid.json";

const directory=resolve(dirname(appPath),"../🚪️io/geometry");
const {updates}=await planarLinePreview();
const modules=new Map([...updates].filter(([path])=>dirname(path)===directory));
plugin({name:"planar-line-preview-test",setup(builder){
 builder.onResolve({filter:/(^|\/)(?:planar-convex-solid|closed-solid-preview|authored-closed-solid|authored-solid-world|certified-placed-preview|certified-type-solid)[.]ts$/u},({path,importer})=>{
  const target=resolve(importer?dirname(importer):process.cwd(),path);
  if(modules.has(target))return {path:target};
 });
 for(const [path,contents] of modules)
  builder.onLoad({filter:new RegExp("^"+path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$")},()=>({contents,loader:"ts",resolveDir:dirname(path)}));
}});
const io=dirname(directory);
const {addProvedAdvancedSolids}=await import(pathToFileURL(resolve(directory,"certified-placed-preview.ts")).href);
const {addCertifiedIfcTypeSolids}=await import(pathToFileURL(resolve(directory,"certified-type-solid.ts")).href);
const {parseIfc4x3Step}=await import(pathToFileURL(resolve(io,"step.ts")).href);
const {extractIfc4x3Triangles}=await import(pathToFileURL(resolve(io,"geometry.ts")).href);
const {previewIfc4x3Type}=await import(pathToFileURL(resolve(io,"type-preview.ts")).href);
type V=[number,number,number];
const {certifyIfcPlanarConvexSolid}=await import(pathToFileURL(resolve(directory,"planar-convex-solid.ts")).href) as {
 certifyIfcPlanarConvexSolid(source:string,item:bigint):Promise<{vertices:V[];triangles:V[];edges:number}>;
};
const cross=([a,b,c]:V,[x,y,z]:V):V=>[b*z-c*y,c*x-a*z,a*y-b*x];
const volume=(vertices:V[],faces:V[])=>faces.reduce((sum,[a,b,c])=>sum+
 vertices[a]!.reduce((dot,value,i)=>dot+value*cross(vertices[b]!,vertices[c]!)[i]!,0)/6,0);

test("native closed shell accepts six exact infinite lines, reversed sense and valid optional plane axes",async()=>{
 const source=await makePlanarLineFixture();
 expect(source.match(/=IFCLINE\(#31/gmu)).toHaveLength(spec.edges);
 expect(source).toContain("IFCAXIS2PLACEMENT3D(#2700,$,$)");
 expect(source).toContain("#2875=IFCDIRECTION((4.,12.,0.))");
 const solid=await certifyIfcPlanarConvexSolid(source,BigInt(spec.item));
 expect(solid.edges).toBe(spec.edges);
 expect(solid.vertices.map(point=>point.join(",")).sort()).toEqual(shape.points.map(point=>point.join(",")).sort());
 expect(volume(solid.vertices,solid.triangles)).toBe(spec.volume);
});

test("inconsistent authored lines and plane bases are refused",async()=>{
 const source=await makePlanarLineFixture();
 for(const row of spec.cases){
  expect(source.split(row.from)).toHaveLength(2);
  await expect(certifyIfcPlanarConvexSolid(source.replace(row.from,row.to),BigInt(spec.item))).rejects.toThrow(row.error);
 }
});

test("WebIFC independently extracts the same positive enclosure with authored line edges",async()=>{
 const dir=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof"),web=createRequire(resolve(dir,"package.json"))(resolve(dir,"web-ifc-api-node.js"));
 expect((await Bun.file(resolve(dir,"package.json")).json()).version).toBe("0.0.81");
 const api=new web.IfcAPI();
 await api.Init();
 const model=api.OpenModel(new TextEncoder().encode(await makePlanarLineFixture()));
 try{
  expect(api.GetLine(model,2801).Dir.value).toBe(3101);
  const results:{points:V[];faces:V[]}[]=[];
  api.StreamMeshes(model,[spec.owner],(mesh:{geometries:{size():number;get(i:number):{geometryExpressID:number}}})=>{
   for(let i=0;i<mesh.geometries.size();i++){
    const g=api.GetGeometry(model,mesh.geometries.get(i).geometryExpressID);
    try{
     const p=api.GetVertexArray(g.GetVertexData(),g.GetVertexDataSize()) as Float32Array;
     const f=api.GetIndexArray(g.GetIndexData(),g.GetIndexDataSize()) as Uint32Array;
     const points:V[]=[],faces:V[]=[];
     for(let j=0;j<p.length;j+=6)points.push([p[j]!,p[j+1]!,p[j+2]!]);
     for(let j=0;j<f.length;j+=3)faces.push([f[j]!,f[j+1]!,f[j+2]!]);
     results.push({points,faces});
    }finally{g.delete();}
   }
  });
  expect(results).toHaveLength(1);
  const {points,faces}=results[0]!;
  expect(faces).toHaveLength(shape.faces.length);
  expect(volume(points,faces)).toBeCloseTo(spec.volume,10);
 }finally{api.CloseModel(model);api.Dispose();}
});

test("the exact straight-line IFC is admitted by the same native type and placed paths as the editor",async()=>{
 const source=await makePlanarLineFixture(),snapshot=await parseIfc4x3Step(source),options={signal:new AbortController().signal};
 const placed=await addProvedAdvancedSolids(snapshot,await extractIfc4x3Triangles(snapshot),options,{read:async()=>source});
 const typed=await addCertifiedIfcTypeSolids(snapshot,43n,source,await previewIfc4x3Type(snapshot,43n),options);
 expect(placed.artifact?.find((row:{productId:bigint})=>row.productId===1001n)?.indices).toHaveLength(12);
 expect(typed.artifact?.find((row:{entityId:bigint})=>row.entityId===2600n)?.indices).toHaveLength(12);
});
