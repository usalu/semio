/** 🧪 Exercises translated, rotated and reflected native occurrence frames. */
import {expect,test} from "bun:test";
import {plugin} from "bun";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {createRequire} from "node:module";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {makePlanarConvexFixture} from "./ifc-planar-convex-solid-fixture.ts";
import {placedMappedSolidPreview} from "./ifc-placed-mapped-solid-preview.ts";
import mapping from "./ifc-placed-mapped-solid-cases.json";
import {withPlanarSolidMap} from "./ifc-placed-mapped-solid-fixture.ts";
import shape from "./ifc-planar-convex-solid.json";

type Point=readonly [number,number,number];
type Mesh={positions:readonly Point[];triangles:readonly Point[];transform:readonly number[];scale:number};
const {updates}=await placedMappedSolidPreview();
const directory=resolve(dirname(appPath),"../🚪️io/geometry");
const selected=new Map([...updates].filter(([path])=>dirname(path)===directory));
plugin({name:"placed-mapped-solid-test",setup(builder){
 const local=/(^|\/)(authored-solid-world|closed-solid-preview|planar-convex-solid|authored-closed-solid)[.]ts$/u;
 builder.onResolve({filter:local},({path,importer})=>{
  const target=resolve(importer?dirname(importer):process.cwd(),path);
  if(selected.has(target))return {path:target};
 });
 for(const [path,contents] of selected){
  const filter=new RegExp("^"+path.replace(/[.*+?^$(){}|[\]\\]/g,"\\$&")+"$");
  builder.onLoad({filter},()=>({contents,loader:"ts",resolveDir:dirname(path)}));
 }
}});
const {readIfcAuthoredSolidWorld}=await import(pathToFileURL(resolve(directory,"authored-solid-world.ts")).href) as {
 readIfcAuthoredSolidWorld(source:string,product:bigint,options:{signal:AbortSignal;current():void}):Promise<Mesh>;
};

const options={signal:new AbortController().signal,current:()=>{}};
const dot=(a:Point,b:Point)=>a[0]*b[0]+a[1]*b[1]+a[2]*b[2];
const cross=([a,b,c]:Point,[x,y,z]:Point):Point=>[b*z-c*y,c*x-a*z,a*y-b*x];
const minus=(a:Point,b:Point):Point=>[a[0]-b[0],a[1]-b[1],a[2]-b[2]];
const volume=(vertices:readonly Point[],triangles:readonly Point[])=>{
 const origin=vertices[0]!;
 return triangles.reduce((sum,[a,b,c])=>sum+dot(minus(vertices[a]!,origin),
  cross(minus(vertices[b]!,origin),minus(vertices[c]!,origin)))/6,0);
};
const extent=(points:readonly Point[])=>[0,1,2].map(axis=>{
 const values=points.map(point=>point[axis]!);
 return Math.max(...values)-Math.min(...values);
});
const rounded=(points:readonly Point[])=>points.map(point=>point.map(value=>value.toFixed(7)).join(",")).sort();
const world=(matrix:readonly number[],point:number[],scale:number)=>[0,1,2].map(axis=>
 (matrix[axis]!*point[0]!+matrix[axis+4]!*point[1]!+matrix[axis+8]!*point[2]!+matrix[axis+12]!)*scale) as unknown as Point;

test("mapped native shells match the authored frame, retain SI units and keep outward winding",async()=>{
 const source=await makePlanarConvexFixture();
 const identity=await readIfcAuthoredSolidWorld(source,1001n,options);
 for(const row of mapping.cases){
  const mesh=await readIfcAuthoredSolidWorld(withPlanarSolidMap(source,row),1001n,options);
  const x=row.axis1??[1,0,0],y=row.axis2??[0,1,0],z=[0,0,1];
  const wanted=shape.points.map(point=>world(identity.transform,mapping.origin.map((value,axis)=>
   value+x[axis]!*point[0]!*row.scale[0]!+y[axis]!*point[1]!*row.scale[1]!+z[axis]!*point[2]!*row.scale[2]!),identity.scale));
  expect(rounded(mesh.positions)).toEqual(rounded(wanted));
  expect(volume(mesh.positions,mesh.triangles)).toBeCloseTo(row.sourceVolume*mesh.scale**3,12);
  expect(mesh.triangles).toEqual(identity.triangles.map(([a,b,c])=>row.winding===1?[a,b,c]:[a,c,b]));
  for(const [axis,length] of extent(mesh.positions).entries())expect(length).toBeCloseTo(row.extents[axis]!*mesh.scale,12);
 }
});

test("singular native mapping remains unsupported before a shell is published",async()=>{
 const source=withPlanarSolidMap(await makePlanarConvexFixture(),{...mapping.invalid,scale:[1,1,1]});
 await expect(readIfcAuthoredSolidWorld(source,1001n,options)).rejects.toThrow("ifc.brep.cap-mapping");
});

test("WebIFC independently preserves the mapped solid size and volume",async()=>{
 const packageDir=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");
 expect((await Bun.file(resolve(packageDir,"package.json")).json()).version).toBe("0.0.81");
 const web=createRequire(resolve(packageDir,"package.json"))(resolve(packageDir,"web-ifc-api-node.js"));
 const api=new web.IfcAPI();
 await api.Init();
 try{
  const source=await makePlanarConvexFixture();
  for(const row of mapping.cases){
   const model=api.OpenModel(new TextEncoder().encode(withPlanarSolidMap(source,row)));
   try{
    const meshes:{positions:Point[];triangles:Point[]}[]=[];
    api.StreamMeshes(model,[1001],(mesh:{geometries:{size():number;get(index:number):{geometryExpressID:number;flatTransformation:number[]}}})=>{
     for(let i=0;i<mesh.geometries.size();i++){
      const place=mesh.geometries.get(i),geometry=api.GetGeometry(model,place.geometryExpressID);
      try{
       const values=api.GetVertexArray(geometry.GetVertexData(),geometry.GetVertexDataSize()) as Float32Array;
       const indices=api.GetIndexArray(geometry.GetIndexData(),geometry.GetIndexDataSize()) as Uint32Array;
       const positions:Point[]=[],triangles:Point[]=[];
       for(let at=0;at<values.length;at+=6)positions.push(world(place.flatTransformation,[...values.slice(at,at+3)],1));
       for(let at=0;at<indices.length;at+=3)triangles.push([indices[at]!,indices[at+1]!,indices[at+2]!]);
       meshes.push({positions,triangles});
      }finally{geometry.delete();}
     }
    });
    expect(meshes).toHaveLength(1);
    const {positions,triangles}=meshes[0]!,scale=.0254;
    expect(Math.abs(volume(positions,triangles))).toBeCloseTo(row.sourceVolume*scale**3,8);
    const sizes=extent(positions).sort((a,b)=>a-b),target=row.extents.map(value=>value*scale).sort((a,b)=>a-b);
    for(const [axis,value] of sizes.entries())expect(value).toBeCloseTo(target[axis]!,8);
   }finally{api.CloseModel(model);}
  }
 }finally{api.Dispose();}
});
