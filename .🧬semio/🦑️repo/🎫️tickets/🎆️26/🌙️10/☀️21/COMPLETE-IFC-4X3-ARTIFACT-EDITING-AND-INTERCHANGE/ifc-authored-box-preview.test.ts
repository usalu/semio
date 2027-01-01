/** 🖼️ Exercises the source-owned diagnostic bridge on a six-face specimen. */
import {test,expect} from "bun:test";
import {plugin} from "bun";
import {dirname} from "node:path";
import {pathToFileURL} from "node:url";
import {Triangle,Vector3} from "three";
import {makeAuthoredBox} from "./ifc-authored-box.ts";
import {worldPath,planarWorldSource} from "./ifc-authored-planar-world-overlay.ts";
import {rectanglePath,signedRectangleSource} from "./ifc-authored-signed-overlay.ts";
plugin({name:"box-preview",setup(b){b.onLoad({filter:/ifc-authored-cap-world[.]ts$/},({path})=>path===worldPath?{contents:planarWorldSource(),loader:"ts",resolveDir:dirname(path)}:undefined);b.onLoad({filter:/ifc-authored-rectangle[.]ts$/},({path})=>path===rectanglePath?{contents:signedRectangleSource(),loader:"ts",resolveDir:dirname(path)}:undefined)}});
const {readIfcAuthoredCapWorld}=await import(pathToFileURL(worldPath).href);
test("six-face owner exposes only its selected planar cap",async()=>{const source=await makeAuthoredBox(),cap=await readIfcAuthoredCapWorld(source,1001n,172n,{signal:new AbortController().signal,current(){},axes:{axis:2,transverse:1,plane:0}});expect(cap.faceCount).toBe(6);expect(cap.triangles).toHaveLength(2);let area=0;for(const ids of cap.triangles){const tri=new Triangle(...ids.map((i:number)=>new Vector3(...cap.positions[i])) as [Vector3,Vector3,Vector3]);area+=tri.getArea();expect(tri.getNormal(new Vector3()).x).toBeCloseTo(1)}expect(area).toBeCloseTo(6*cap.scale**2);expect(await makeAuthoredBox()).toBe(source)});

test("mapped product identity occurrence preserves authored face",async()=>{
 const {makeMappedAuthoredBox}=await import("./ifc-authored-box-mapped.ts"),source=await makeMappedAuthoredBox();
 const face=await readIfcAuthoredCapWorld(source,1001n,172n,{signal:new AbortController().signal,current(){},axes:{axis:2,transverse:1,plane:0}});expect(face.face).toBe(172n);expect(face.faceCount).toBe(6);
});

test("nonidentity, near-identity rounded values and ambiguous mapping owners refuse",async()=>{
 const {makeMappedAuthoredBox}=await import("./ifc-authored-box-mapped.ts"),source=await makeMappedAuthoredBox(),op="#2008=IFCCARTESIANTRANSFORMATIONOPERATOR3D($,$,#47,1.,$);";
 expect(source.split(op)).toHaveLength(2);const insert=(text:string,row:string)=>{const at=text.lastIndexOf("ENDSEC;");return text.slice(0,at)+row+"\n"+text.slice(at)},rotated=insert(source.replace(op,"#2008=IFCCARTESIANTRANSFORMATIONOPERATOR3D(#2010,$,#47,1.,$);"),"#2010=IFCDIRECTION((0.,1.,0.));"),rounded=source.replace(op,"#2008=IFCCARTESIANTRANSFORMATIONOPERATOR3D($,$,#47,1.00000000000000001,$);"),ambiguous=insert(source,"#2011=IFCREPRESENTATIONMAP(#45,#46);");
 for(const bad of [rotated,rounded,ambiguous]){expect(bad).not.toBe(source);await expect(readIfcAuthoredCapWorld(bad,1001n,172n,{signal:new AbortController().signal,current(){},axes:{axis:2,transverse:1,plane:0}})).rejects.toThrow()}
});
