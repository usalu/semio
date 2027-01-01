/** 🧪 Exercises unique face dispatch and existing cube fallback. */
import {test,expect} from "bun:test";
import {plugin} from "bun";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import Ajv from "ajv";
import {Vector2} from "three";
import {makeAuthoredBox} from "./ifc-authored-box.ts";
import {worldPath,planarWorldSource} from "./ifc-authored-planar-world-overlay.ts";
import {rectanglePath,signedRectangleSource} from "./ifc-authored-signed-overlay.ts";
import {parseIfc4x3Step} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import cases from "./ifc-authored-panel-dispatch-case.json";
import schema from "./ifc-authored-panel-dispatch.schema.json";
plugin({name:"panel-planar",setup(b){b.onLoad({filter:/ifc-authored-cap-world[.]ts$/},({path})=>path===worldPath?{contents:planarWorldSource(),loader:"ts",resolveDir:dirname(path)}:undefined);b.onLoad({filter:/ifc-authored-rectangle[.]ts$/},({path})=>path===rectanglePath?{contents:signedRectangleSource(),loader:"ts",resolveDir:dirname(path)}:undefined)}});
const {readIfcAuthoredCapWorld}=await import(pathToFileURL(worldPath).href),{resolveAuthoredPanel,projectAuthoredPanel}=await import("./ifc-authored-panel-dispatch.ts");
test("unique spline face reaches bounded world panel, current source is enforced",async()=>{
 expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
 const source=await makeAuthoredBox(),snapshot=await parseIfc4x3Step(source),signal=new AbortController().signal,result=await resolveAuthoredPanel(snapshot,new Blob([source]),1001n,{signal,current(){},planar:readIfcAuthoredCapWorld});
 expect(result.kind).toBe("planar-world");expect(result.faceId).toBe(172n);expect(result.axis).toBe(0);expect(result.positions).toHaveLength(4);const projected=projectAuthoredPanel(result);expect(projected).toHaveLength(4);expect(Math.min(...projected.map((p:any)=>p[0]))).toBeCloseTo(20);expect(Math.max(...projected.map((p:any)=>p[0]))).toBeCloseTo(220);expect(Math.min(...projected.map((p:any)=>p[1]))).toBeCloseTo(53.3333333333);const expected=[[20,186.66666666666666],[220,186.66666666666666],[220,53.333333333333336],[20,53.333333333333336]];for(let i=0;i<4;i++)expect(new Vector2(...projected[i]).distanceTo(new Vector2(...expected[i] as [number,number]))).toBeLessThan(1e-10);
 snapshot.entities.find(e=>e.id===172n)!.args[2]={kind:"enum",value:"T"};expect(()=>projectAuthoredPanel(result)).toThrow();await expect(resolveAuthoredPanel(snapshot,new Blob([source]),1001n,{signal,current(){},planar:readIfcAuthoredCapWorld})).rejects.toThrow();
});
test("original cube selects its existing authored-cap fallback",async()=>{
 const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official"),source=await Bun.file(resolve(root,"cube-advanced-brep.ifc")).text(),snapshot=await parseIfc4x3Step(source);
 const result=await resolveAuthoredPanel(snapshot,new Blob([source]),181n,{signal:new AbortController().signal,current(){},planar:readIfcAuthoredCapWorld});expect(result.kind).toBe("existing");expect(result.faceId).toBe(115n);
});

test("source mutation and supersession during face resolution cannot publish",async()=>{
 const source=await makeAuthoredBox(),snapshot=await parseIfc4x3Step(source),signal=new AbortController().signal;
 const changing=async(...args:any[])=>{const result=await readIfcAuthoredCapWorld(...args);snapshot.entities.find(e=>e.id===172n)!.args[2]={kind:"enum",value:"T"};return result};
 await expect(resolveAuthoredPanel(snapshot,new Blob([source]),1001n,{signal,current(){},planar:changing})).rejects.toThrow();
 const fresh=await parseIfc4x3Step(source);let valid=true;const superseding=async(...args:any[])=>{const result=await readIfcAuthoredCapWorld(...args);valid=false;return result};
 await expect(resolveAuthoredPanel(fresh,new Blob([source]),1001n,{signal,current(){if(!valid)throw Error("superseded")},planar:superseding})).rejects.toThrow("superseded");
});

test("cooperative progress can cancel before panel publication",async()=>{
 const source=await makeAuthoredBox(),snapshot=await parseIfc4x3Step(source),controller=new AbortController();let saw=false;
 await expect(resolveAuthoredPanel(snapshot,new Blob([source]),1001n,{signal:controller.signal,current(){},planar:readIfcAuthoredCapWorld,progress(){saw=true;controller.abort()}})).rejects.toThrow();expect(saw).toBe(true);
});

test("validated mapped occurrence reaches the same one-face panel",async()=>{
 const {makeMappedAuthoredBox}=await import("./ifc-authored-box-mapped.ts"),source=await makeMappedAuthoredBox(),snapshot=await parseIfc4x3Step(source),result=await resolveAuthoredPanel(snapshot,new Blob([source]),1001n,{signal:new AbortController().signal,current(){},planar:readIfcAuthoredCapWorld});
 expect(result.kind).toBe("planar-world");expect(result.faceId).toBe(172n);expect(projectAuthoredPanel(result)).toHaveLength(4);
});
