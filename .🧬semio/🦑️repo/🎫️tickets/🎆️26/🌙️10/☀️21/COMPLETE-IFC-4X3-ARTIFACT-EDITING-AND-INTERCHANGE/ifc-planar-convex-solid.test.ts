/** 🧪 Checks a native oblique AdvancedBrep against independent tetrahedral arithmetic. */
import {expect,test} from "bun:test";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import shape from "./ifc-planar-convex-solid.json";
import {makePlanarConvexFixture} from "./ifc-planar-convex-solid-fixture.ts";
import {certifyIfcPlanarConvexSolid} from "./ifc-planar-convex-solid.ts";

type Point=[number,number,number];
const vec=(a:number[],b:number[])=>b.map((value,i)=>value-a[i]!) as Point;
const cross=([a,b,c]:Point,[x,y,z]:Point):Point=>[b*z-c*y,c*x-a*z,a*y-b*x];
const dot=(a:number[],b:number[])=>a.reduce((sum,value,i)=>sum+value*b[i]!,0);
test("an authored oblique closed plane shell retains its native vertices and outward volume",async()=>{
 const source=await makePlanarConvexFixture(),solid=await certifyIfcPlanarConvexSolid(source,2600n);
 expect(solid.item).toBe(2600n);
 expect(solid.faces).toHaveLength(4);
 expect(solid.triangles).toHaveLength(4);
 expect(solid.vertices.map(p=>p.join(",")).sort()).toEqual(shape.points.map(p=>p.join(",")).sort());
 const orientedVolume=solid.triangles.reduce((sum,[a,b,c])=>sum+dot(solid.vertices[a]!,cross(solid.vertices[b]!,solid.vertices[c]!))/6,0);
 const [a,b,c,d]=shape.points;
 expect(orientedVolume).toBe(shape.volume);
 expect(dot(vec(a!,d!),cross(vec(a!,b!),vec(a!,c!)))/6).toBe(shape.volume);
});

test("wrong face ownership, nonplanar vertices and curved edge controls fail closed",async()=>{
 const source=await makePlanarConvexFixture();
 const edits=[
  ["#2601=IFCCLOSEDSHELL((#2862,#2878,#2894,#2910));","#2601=IFCCLOSEDSHELL((#2862,#2878,#2894));",/aggregate/],
  ["#2862=IFCADVANCEDFACE((#2857),#2861,.T.);","#2862=IFCADVANCEDFACE((#2857),#2861,.F.);",/face-winding/],
  ["#2858=IFCDIRECTION((0.,0.,-24.));","#2858=IFCDIRECTION((0.,1.,-24.));",/unbound-plane/],
  ["#2801=IFCPOLYLINE((#2700,#2702));","#2801=IFCPOLYLINE((#2700,#2701,#2702));",/curved-edge/],
 ] as const;
 for(const [before,after,reason] of edits){
  expect(source.split(before)).toHaveLength(2);
  await expect(certifyIfcPlanarConvexSolid(source.replace(before,after),2600n)).rejects.toThrow(reason);
 }
 const controller=new AbortController();controller.abort();
 await expect(certifyIfcPlanarConvexSolid(source,2600n,{signal:controller.signal})).rejects.toThrow();
});

test("WebIFC independently retains the mapped oblique shell and its native signed volume",async()=>{
 const packageDir=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");
 expect((await Bun.file(resolve(packageDir,"package.json")).json()).version).toBe("0.0.81");
 const web=createRequire(resolve(packageDir,"package.json"))(resolve(packageDir,"web-ifc-api-node.js"));
 const api=new web.IfcAPI();
 await api.Init();
 const model=api.OpenModel(new TextEncoder().encode(await makePlanarConvexFixture()));
 try{
  const owner=api.GetLine(model,2600),shell=api.GetLine(model,owner.Outer.value);
  expect(shell.CfsFaces.map((face:{value:number})=>face.value)).toEqual([2862,2878,2894,2910]);
  const result:{volume:number;vertices:Point[];triangles:number}[]=[];
  api.StreamMeshes(model,[1001],(mesh:{geometries:{size():number;get(index:number):{geometryExpressID:number}}})=>{
   for(let i=0;i<mesh.geometries.size();i++){
    const geometry=api.GetGeometry(model,mesh.geometries.get(i).geometryExpressID);
    try{
     const values=api.GetVertexArray(geometry.GetVertexData(),geometry.GetVertexDataSize()) as Float32Array;
     const indices=api.GetIndexArray(geometry.GetIndexData(),geometry.GetIndexDataSize()) as Uint32Array;
     const vertices:Point[]=[];
     for(let at=0;at<values.length;at+=6)vertices.push([values[at]!,values[at+1]!,values[at+2]!]);
     let volume=0;
     for(let at=0;at<indices.length;at+=3){
      const a=vertices[indices[at]!]!,b=vertices[indices[at+1]!]!,c=vertices[indices[at+2]!]!;
      volume+=dot(a,cross(b,c))/6;
     }
     result.push({volume,vertices,triangles:indices.length/3});
    }finally{geometry.delete();}
   }
  });
  expect(result).toHaveLength(1);
  const {volume,vertices,triangles}=result[0]!;
  expect(triangles).toBe(shape.faces.length);
  expect(volume).toBeCloseTo(shape.volume,10);
  const offset=[0,1,2].map(axis=>Math.min(...vertices.map(point=>point[axis]!)));
  const normalized=[...new Set(vertices.map(point=>point.map((value,i)=>value-offset[i]!).join(",")))].sort();
  expect(normalized).toEqual(shape.points.map(point=>point.join(",")).sort());
 }finally{api.CloseModel(model);api.Dispose();}
});
