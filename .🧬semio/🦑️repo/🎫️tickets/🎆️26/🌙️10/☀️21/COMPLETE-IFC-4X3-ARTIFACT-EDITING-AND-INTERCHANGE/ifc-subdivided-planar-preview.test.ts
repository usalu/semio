/** 🧪 Verifies that an IFC edge subdivision survives the native closed solid certificate. */
import {expect,test} from "bun:test";
import {plugin} from "bun";
import {createRequire} from "node:module";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {readCapturedSolidSources} from "./ifc-r386-captured-sources.ts";
import {makeSubdividedPlanarFixture} from "./ifc-subdivided-planar-fixture.ts";
import vector from "./ifc-subdivided-planar-cases.json";

const dir=resolve(dirname(appPath),"../🚪️io/geometry");
const {updates}=await readCapturedSolidSources("r385");
const proof=resolve(dir,"planar-convex-solid.ts");
plugin({name:"subdivided-planar-preview-test",setup(builder){
 builder.onResolve({filter:/planar-convex-solid[.]ts$/u},()=>({path:proof}));
 builder.onLoad({filter:/planar-convex-solid[.]ts$/u},()=>({contents:updates.get(proof)!,loader:"ts",resolveDir:dir}));
}});
type V=[number,number,number];
const {certifyIfcPlanarConvexSolid}=await import(pathToFileURL(proof).href) as {
 certifyIfcPlanarConvexSolid(source:string,item:bigint):Promise<{vertices:V[];triangles:V[];edges:number}>;
};
const cross=([a,b,c]:V,[x,y,z]:V):V=>[b*z-c*y,c*x-a*z,a*y-b*x];
const volume=(vertices:V[],faces:V[])=>faces.reduce((sum,[a,b,c])=>sum+
 vertices[a]!.reduce((dot,value,i)=>dot+value*cross(vertices[b]!,vertices[c]!)[i]!,0)/6,0);

test("native closed shell preserves collinear vertices and every split edge has two opposite incidences",async()=>{
 const source=await makeSubdividedPlanarFixture(),solid=await certifyIfcPlanarConvexSolid(source,BigInt(vector.item));
 expect(solid.edges).toBe(vector.authoredEdges);
 expect(solid.triangles).toHaveLength(vector.triangles);
 expect(solid.vertices.map(point=>point.join(",")).sort()).toEqual(vector.points.map(point=>point.join(",")).sort());
 expect(volume(solid.vertices,solid.triangles)).toBe(vector.volume);
 const edges=new Map<string,number[]>(),split=solid.vertices.findIndex(point=>point.join(",")===vector.split.join(","));
 for(const triangle of solid.triangles)for(const [i,a] of triangle.entries()){
  const b=triangle[(i+1)%3]!,key=[Math.min(a,b),Math.max(a,b)].join(","),track=edges.get(key)??[];
  track.push(a<b?1:-1);edges.set(key,track);
 }
 expect([...edges.values()].every(row=>row.length===2&&row[0]===-row[1]!)).toBe(true);
 for(const endpoint of vector.splitEndpoints){
  const at=solid.vertices.findIndex(point=>point.join(",")===endpoint.join(","));
  expect(edges.get([Math.min(at,split),Math.max(at,split)].join(","))).toHaveLength(2);
 }
});

test("folded edges remain refused",async()=>{
 const source=await makeSubdividedPlanarFixture();
 const broken=source.replace("IFCCARTESIANPOINT((0.,3.,0.))","IFCCARTESIANPOINT((0.,7.,0.))");
 expect(broken).not.toBe(source);
 await expect(certifyIfcPlanarConvexSolid(broken,BigInt(vector.item))).rejects.toThrow("edge-direction");
});

test("WebIFC independently extracts the same positive enclosure after subdivision",async()=>{
 const packages=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof"),web=createRequire(resolve(packages,"package.json"))(resolve(packages,"web-ifc-api-node.js"));
 expect((await Bun.file(resolve(packages,"package.json")).json()).version).toBe("0.0.81");
 const api=new web.IfcAPI();
 await api.Init();
 const model=api.OpenModel(new TextEncoder().encode(await makeSubdividedPlanarFixture()));
 try{
  expect(api.GetLine(model,3202).EdgeStart.value).toBe(3201);
  const measured:number[]=[];
  api.StreamMeshes(model,[vector.owner],(mesh:{geometries:{size():number;get(i:number):{geometryExpressID:number}}})=>{
   for(let i=0;i<mesh.geometries.size();i++){
    const g=api.GetGeometry(model,mesh.geometries.get(i).geometryExpressID);
    try{
     const p=api.GetVertexArray(g.GetVertexData(),g.GetVertexDataSize()) as Float32Array;
     const f=api.GetIndexArray(g.GetIndexData(),g.GetIndexDataSize()) as Uint32Array;
     const points:V[]=[],faces:V[]=[];
     for(let j=0;j<p.length;j+=6)points.push([p[j]!,p[j+1]!,p[j+2]!]);
     for(let j=0;j<f.length;j+=3)faces.push([f[j]!,f[j+1]!,f[j+2]!]);
     measured.push(volume(points,faces));
    }finally{g.delete();}
   }
  });
  expect(measured).toHaveLength(1);
  expect(measured[0]!).toBeCloseTo(vector.volume,10);
 }finally{api.CloseModel(model);api.Dispose();}
});
