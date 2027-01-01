/** 🧪 Checks an exactly planar authored rectangle against Three.js. */
import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Vector3,Triangle} from "three";
import {plugin} from "bun";
import {dirname,resolve} from "node:path";
import {rectanglePath,signedRectangleSource} from "./ifc-authored-signed-overlay.ts";
import cases from "./ifc-authored-planar-mesh-case.json";
import schema from "./ifc-authored-planar-mesh.schema.json";
plugin({name:"signed-rectangle",setup(b){b.onLoad({filter:/ifc-authored-rectangle[.]ts$/},({path})=>path===rectanglePath?{contents:signedRectangleSource(),loader:"ts",resolveDir:dirname(path)}:undefined)}});
const {authoredPlanarMesh}=await import("./ifc-authored-planar-mesh.ts");
const source=await Bun.file(resolve(import.meta.dirname,"ifc-authored-rectangle-second.ifc")).text(),flat=source.replaceAll("((1.4,","((1.,");
test("source-owned axis-aligned planar image has exactly two oriented triangles",async()=>{
 expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
 const mesh=await authoredPlanarMesh(flat,{face:172n,axis:2,transverse:1,plane:0});
 expect(mesh.triangles).toHaveLength(2);let area=0;for(const ids of mesh.triangles){const tri=new Triangle(...ids.map(i=>new Vector3(...mesh.vertices[i]!)) as [Vector3,Vector3,Vector3]);area+=tri.getArea();expect(tri.getNormal(new Vector3()).dot(new Vector3(...mesh.normal))).toBeGreaterThan(.999999999)}expect(area).toBe(cases.area);expect(mesh.normal).toEqual([1,0,0]);
});
test("nonplanar, curved boundary and authentic unowned trims refuse",async()=>{
 await expect(authoredPlanarMesh(source,{face:172n,axis:2,transverse:1,plane:0})).rejects.toThrow();
 const curved=flat.replace("#104=IFCCARTESIANPOINT((1.,5.,-0.3));","#104=IFCCARTESIANPOINT((1.,5.1,-0.3));");await expect(authoredPlanarMesh(curved,{face:172n,axis:2,transverse:1,plane:0})).rejects.toThrow();
 const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official");for(const [name,face] of [["cube-advanced-brep.ifc",131n],["basin-advanced-brep.ifc",565n]] as const)await expect(authoredPlanarMesh(await Bun.file(resolve(root,name)).text(),{face,axis:2,transverse:1,plane:0})).rejects.toThrow();
});

test("reversed parameter directions retain correct authored face winding",async()=>{
 for(const sy of [1,-1])for(const sz of [1,-1]){
  const reflected=flat.replace(/(#\d+=IFCCARTESIANPOINT\(\()([^()]*)\)(\);)/g,(_,head,coords,tail)=>{const a=coords.split(",");if(a.length!==3)return head+coords+")"+tail;for(const [i,sign] of [[1,sy],[2,sz]])if(sign===-1)a[i]=a[i].startsWith("-")?a[i].slice(1):"-"+a[i];return head+a.join(",")+")"+tail});
  const mesh=await authoredPlanarMesh(reflected,{face:172n,axis:2,transverse:1,plane:0});let area=0;for(const ids of mesh.triangles){const tri=new Triangle(...ids.map(i=>new Vector3(...mesh.vertices[i]!)) as [Vector3,Vector3,Vector3]);area+=tri.getArea();expect(tri.getNormal(new Vector3()).dot(new Vector3(...mesh.normal))).toBeGreaterThan(.999999999)}expect(area).toBe(6);expect(mesh.normal[0]).toBe(sy*sz);
 }
});
