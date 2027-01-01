/** 🛡️ Adversarial direct and mapped product-owner checks. */
import {test,expect} from "bun:test";
import {plugin} from "bun";
import {dirname} from "node:path";
import {pathToFileURL} from "node:url";
import {makeAuthoredBox} from "./ifc-authored-box.ts";
import {makeMappedAuthoredBox} from "./ifc-authored-box-mapped.ts";
import {worldPath} from "./ifc-authored-planar-world-overlay.ts";
import {exclusivePlanarWorldSource} from "./ifc-authored-box-exclusive-overlay.ts";
import {rectanglePath,signedRectangleSource} from "./ifc-authored-signed-overlay.ts";
import {parseIfc4x3Step,writeIfc4x3Step} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
plugin({name:"exclusive-box-world",setup(b){b.onLoad({filter:/ifc-authored-cap-world[.]ts$/},({path})=>path===worldPath?{contents:exclusivePlanarWorldSource(),loader:"ts",resolveDir:dirname(path)}:undefined);b.onLoad({filter:/ifc-authored-rectangle[.]ts$/},({path})=>path===rectanglePath?{contents:signedRectangleSource(),loader:"ts",resolveDir:dirname(path)}:undefined)}});
const {readIfcAuthoredCapWorld}=await import(pathToFileURL(worldPath).href),options={signal:new AbortController().signal,current(){},axes:{axis:2,transverse:1,plane:0}};
test("mapped strict-pass box is admitted while old double-owned shape is rejected",async()=>{
 const good=await makeMappedAuthoredBox(),bad=await makeAuthoredBox();expect((await readIfcAuthoredCapWorld(good,1001n,172n,options)).face).toBe(172n);await expect(readIfcAuthoredCapWorld(bad,1001n,172n,options)).rejects.toThrow();
});
test("duplicate product owning the same shape is refused",async()=>{
 const snapshot=await parseIfc4x3Step(await makeMappedAuthoredBox()),original=snapshot.entities.find(e=>e.id===1001n)!;snapshot.entities.push({...original,id:2011n,args:original.args.map((x,i)=>i===0?{kind:"string",value:"1AAAAAAAAAAAAAAAAAAAAA"}:x)});const source=await writeIfc4x3Step(snapshot);await expect(readIfcAuthoredCapWorld(source,1001n,172n,options)).rejects.toThrow();
});

test("a separately product-owned direct representation remains eligible",async()=>{
 const snapshot=await parseIfc4x3Step(await makeAuthoredBox()),shape=snapshot.entities.find(e=>e.id===1002n)!,ref=(value:bigint)=>({kind:"reference" as const,value}),text=(value:string)=>({kind:"string" as const,value}),agg=(value:any[])=>({kind:"aggregate" as const,value});shape.args[2]=agg([ref(2006n)]);snapshot.entities.push({id:2006n,name:"IFCSHAPEREPRESENTATION",args:[ref(2n),text("Body"),text("AdvancedBrep"),agg([ref(2000n)])]});const source=await writeIfc4x3Step(snapshot);expect((await readIfcAuthoredCapWorld(source,1001n,172n,options)).face).toBe(172n);
});

test("mapped outer representation cannot also belong to a second map",async()=>{
 const snapshot=await parseIfc4x3Step(await makeMappedAuthoredBox()),ref=(value:bigint)=>({kind:"reference" as const,value});snapshot.entities.push({id:2012n,name:"IFCREPRESENTATIONMAP",args:[ref(45n),ref(2006n)]});const source=await writeIfc4x3Step(snapshot);await expect(readIfcAuthoredCapWorld(source,1001n,172n,options)).rejects.toThrow();
});

test("original curved cube remains on its original face fallback",async()=>{
 const {resolve}=await import("node:path"),{resolveAuthoredPanel}=await import("./ifc-authored-panel-dispatch.ts"),root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official"),source=await Bun.file(resolve(root,"cube-advanced-brep.ifc")).text(),snapshot=await parseIfc4x3Step(source),result=await resolveAuthoredPanel(snapshot,new Blob([source]),181n,{signal:new AbortController().signal,current(){},planar:readIfcAuthoredCapWorld});
 expect(result.kind).toBe("existing");expect(result.faceId).toBe(115n);
});
