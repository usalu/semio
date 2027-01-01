/** 🧪 Verifies complete AdvancedBrep placement follows the real represented occurrence. */
import {expect,test} from "bun:test";
import {plugin} from "bun";
import {dirname} from "node:path";
import {pathToFileURL} from "node:url";
import {makeMappedAuthoredBox} from "./ifc-authored-box-mapped.ts";
import {authoredSolidWorldSource} from "./ifc-authored-solid-world-overlay.ts";
import {worldPath as solidWorldPath} from "./ifc-authored-planar-world-overlay.ts";
plugin({name:"authored-solid-world-proof",setup(builder){
 builder.onLoad({filter:/[/\\]ifc-authored-cap-world[.]ts$/u},({path})=>path===solidWorldPath?
  {contents:authoredSolidWorldSource(),loader:"ts",resolveDir:dirname(solidWorldPath)}:undefined);
}});
const {readIfcAuthoredSolidWorld}=await import(pathToFileURL(solidWorldPath).href);
const request=()=>({signal:new AbortController().signal,current(){}});
test("the complete box follows its mapped occurrence and authored IFC placement units",async()=>{
 const source=await makeMappedAuthoredBox(),original=await readIfcAuthoredSolidWorld(source,1001n,request());
 expect(original.style).toBe("declared-shell-neutral");
 expect(original.faceCount).toBe(6);
 expect(original.positions).toHaveLength(8);
 expect(original.triangles).toHaveLength(12);
 const anchor="#1003=IFCLOCALPLACEMENT($,#45);";
 expect(source.split(anchor)).toHaveLength(2);
 const moved=source.replace(anchor,"#1003=IFCLOCALPLACEMENT($,#2011);\n#2010=IFCCARTESIANPOINT((12.,0.,0.));\n#2011=IFCAXIS2PLACEMENT3D(#2010,$,$);");
 const transformed=await readIfcAuthoredSolidWorld(moved,1001n,request());
 expect(transformed.triangles).toEqual(original.triangles);
 for(const [i,p] of transformed.positions.entries()){
  const from=original.positions[i]!;
  expect([p[1],p[2]]).toEqual([from[1],from[2]]);
  expect(p[0]-from[0]).toBeCloseTo(12*original.scale,12);
 }
 const at=source.lastIndexOf("ENDSEC;");
 const styled=source.slice(0,at)+"#2012=IFCSTYLEDITEM(#2000,(#52),$);\n"+source.slice(at);
 await expect(readIfcAuthoredSolidWorld(styled,1001n,request())).rejects.toThrow("ifc.brep.cap-style");
 await expect(readIfcAuthoredSolidWorld(source,1003n,request())).rejects.toThrow("ifc.brep.cap-owner");
 await expect(readIfcAuthoredSolidWorld(source,1001n,{...request(),current(){throw Error("superseded");}})).rejects.toThrow("superseded");
});
