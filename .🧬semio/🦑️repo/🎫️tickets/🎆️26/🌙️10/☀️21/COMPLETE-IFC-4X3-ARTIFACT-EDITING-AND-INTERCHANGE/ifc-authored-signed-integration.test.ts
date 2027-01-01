/** 🔬 Tests reflected authored neutral faces with independent NURBS observations. */
import {test,expect} from "bun:test";
import {plugin} from "bun";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {Vector3,Vector4} from "three";
import {NURBSSurface} from "three/addons/curves/NURBSSurface.js";
import {rectanglePath,signedRectangleSource} from "./ifc-authored-signed-overlay.ts";
import cases from "./ifc-authored-rectangle-cases.json";
plugin({name:"signed-rectangle",setup(b){b.onLoad({filter:/ifc-authored-rectangle[.]ts$/},({path})=>path===rectanglePath?{contents:signedRectangleSource(),loader:"ts",resolveDir:dirname(path)}:undefined)}});
const {certifyAuthoredRectangle}=await import(pathToFileURL(rectanglePath).href);
const source=await Bun.file(resolve(import.meta.dirname,"ifc-authored-rectangle-second.ifc")).text(),row=cases.fixtures[1]!;
const reflect=(s:string,sy:number,sz:number)=>s.replace(/(#\d+=IFCCARTESIANPOINT\(\()([^()]*)\)(\);)/g,(_,head,coords,tail)=>{const a=coords.split(",");if(a.length!==3)return head+coords+")"+tail;for(const [i,sign] of [[1,sy],[2,sz]])if(sign===-1)a[i]=a[i].startsWith("-")?a[i].slice(1):"-"+a[i];return head+a.join(",")+")"+tail});
test("four authored reflections preserve exact absolute bounds and signed derivatives",async()=>{
 for(const sy of [1,-1])for(const sz of [1,-1]){
  const input=reflect(source,sy,sz),proof=await certifyAuthoredRectangle(input,{face:172n,axis:2,transverse:1});
  expect(proof.derivativeSign).toBe(sz);expect(proof.separationSign).toBe(sy);expect(proof.derivativeMin).toBe("18000000000000000");expect(proof.separationMin).toBe("30000000000000000");
  const net=row.controls.map(p=>[new Vector4(p[0]!,p[1]!*sy,p[2]!*sz,1),new Vector4(p[0]!, (p[1]!+row.width)*sy,p[2]!*sz,1)]),surface=new NURBSSurface(3,1,[0,0,0,0,1,1,1,1],[0,0,1,1],net);
  for(let i=0;i<8;i++)for(let j=0;j<8;j++){const a=new Vector3(),u=new Vector3(),v=new Vector3();surface.getPoint(i/8,j/8,a);surface.getPoint((i+1)/8,j/8,u);surface.getPoint(i/8,(j+1)/8,v);expect((u.z-a.z)*sz).toBeGreaterThan(0);expect((v.y-a.y)*sy).toBeGreaterThan(0);expect(u.sub(a).cross(v.sub(a)).length()).toBeGreaterThan(0)}
 }
});
test("authentic cube and basin remain refused",async()=>{
 const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official");
 for(const [name,face] of [["cube-advanced-brep.ifc",131n],["basin-advanced-brep.ifc",565n]] as const)await expect(certifyAuthoredRectangle(await Bun.file(resolve(root,name)).text(),{face,axis:2,transverse:1})).rejects.toThrow();
});
