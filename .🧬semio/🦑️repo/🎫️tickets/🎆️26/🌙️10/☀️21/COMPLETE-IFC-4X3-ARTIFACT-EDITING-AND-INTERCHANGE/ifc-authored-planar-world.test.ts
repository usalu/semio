/** 🧪 Checks guarded neutral planar-face world geometry without a browser. */
import {test,expect} from "bun:test";
import {plugin} from "bun";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import Ajv from "ajv";
import {Matrix4,Triangle,Vector3} from "three";
import {worldPath,planarWorldSource} from "./ifc-authored-planar-world-overlay.ts";
import {rectanglePath,signedRectangleSource} from "./ifc-authored-signed-overlay.ts";
import {makeIfcTexturePreviewFixture} from "./ifc-texture-preview-fixture.ts";
import {parseIfc4x3Step,writeIfc4x3Step} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import cases from "./ifc-authored-planar-world-case.json";
import schema from "./ifc-authored-planar-world.schema.json";
plugin({name:"world-planar-virtual",setup(b){b.onLoad({filter:/ifc-authored-cap-world[.]ts$/},({path})=>path===worldPath?{contents:planarWorldSource(),loader:"ts",resolveDir:dirname(path)}:undefined);b.onLoad({filter:/ifc-authored-rectangle[.]ts$/},({path})=>path===rectanglePath?{contents:signedRectangleSource(),loader:"ts",resolveDir:dirname(path)}:undefined)}});
const {readIfcAuthoredCapWorld}=await import(pathToFileURL(worldPath).href);
const ref=(value:bigint)=>({kind:"reference" as const,value}),agg=(value:any[])=>({kind:"aggregate" as const,value}),text=(value:string)=>({kind:"string" as const,value});
async function fixture(){const snapshot=await parseIfc4x3Step((await makeIfcTexturePreviewFixture({placed:true})).toString()),neutral=await Bun.file(resolve(import.meta.dirname,"ifc-authored-rectangle-second.ifc")).text(),flat=neutral.replaceAll("((1.4,","((1.,");const partial=await parseIfc4x3Step(flat);snapshot.entities.push(...partial.entities.filter(e=>e.id>=101n&&e.id<=173n));const shape=snapshot.entities.find(e=>e.id===46n)!;shape.args[2]=text("AdvancedBrep");shape.args[3]=agg([ref(2000n)]);snapshot.entities.push({id:2000n,name:"IFCADVANCEDBREP",args:[ref(2001n)]},{id:2001n,name:"IFCCLOSEDSHELL",args:[agg([ref(172n)])]});return writeIfc4x3Step(snapshot)}
test("neutral selected face obtains owned world placement and source-preserving result",async()=>{expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);const source=await fixture(),controller=new AbortController(),cap=await readIfcAuthoredCapWorld(source,1001n,172n,{signal:controller.signal,current(){},axes:{axis:2,transverse:1,plane:0}});expect(cap.triangles).toHaveLength(2);let area=0;for(const ids of cap.triangles){const tri=new Triangle(...ids.map((i:number)=>new Vector3(...cap.positions[i])) as [Vector3,Vector3,Vector3]);area+=tri.getArea();expect(tri.getNormal(new Vector3()).length()).toBeCloseTo(1)}expect(area).toBeCloseTo(6*cap.scale**2);expect(await fixture()).toBe(source)});
test("stale, cancelled, wrong owner and nonadmitted faces refuse",async()=>{const source=await fixture(),controller=new AbortController();await expect(readIfcAuthoredCapWorld(source,1001n,172n,{signal:controller.signal,current(){throw Error("stale")},axes:{axis:2,transverse:1,plane:0}})).rejects.toThrow("stale");controller.abort();await expect(readIfcAuthoredCapWorld(source,1001n,172n,{signal:controller.signal,current(){},axes:{axis:2,transverse:1,plane:0}})).rejects.toThrow();const c=new AbortController();await expect(readIfcAuthoredCapWorld(source,1001n,171n,{signal:c.signal,current(){},axes:{axis:2,transverse:1,plane:0}})).rejects.toThrow();});

test("millimetre product rotation and translation agree with independent Three.js",async()=>{
 const source=await fixture(),snapshot=await parseIfc4x3Step(source),get=(id:bigint)=>snapshot.entities.find(e=>e.id===id)!,{ifcReal}=await import("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts"),unset={kind:"unset" as const};
 get(1003n).args[1]=ref(2002n);snapshot.entities.push({id:2002n,name:"IFCAXIS2PLACEMENT3D",args:[ref(2003n),ref(2005n),ref(2004n)]},{id:2003n,name:"IFCCARTESIANPOINT",args:[agg([ifcReal(10),ifcReal(20),ifcReal(30)])]},{id:2004n,name:"IFCDIRECTION",args:[agg([ifcReal(0),ifcReal(1),ifcReal(0)])]},{id:2005n,name:"IFCDIRECTION",args:[agg([ifcReal(0),ifcReal(0),ifcReal(1)])]});
 const unit=snapshot.entities.find(e=>e.name==="IFCSIUNIT"&&e.args[1]?.kind==="enum"&&e.args[1].value==="LENGTHUNIT")!;unit.args[2]={kind:"enum",value:"MILLI"};const assigned=(get(4n).args[0] as any).value;assigned[assigned.findIndex((v:any)=>v.value===10n)]=ref(unit.id);
 const modified=await writeIfc4x3Step(snapshot),cap=await readIfcAuthoredCapWorld(modified,1001n,172n,{signal:new AbortController().signal,current(){},axes:{axis:2,transverse:1,plane:0}}),matrix=new Matrix4().makeRotationZ(Math.PI/2).setPosition(10,20,30),corners=[[1,2,-1],[1,5,-1],[1,5,1],[1,2,1]];
 expect(cap.scale).toBe(.001);for(let i=0;i<4;i++){const point=new Vector3(...corners[i] as [number,number,number]).applyMatrix4(matrix).multiplyScalar(.001);expect(point.distanceTo(new Vector3(...cap.positions[i]))).toBeLessThan(1e-14)}expect(await writeIfc4x3Step(snapshot)).toBe(modified);
});

test("real cube retains fallback and mid-operation supersession publishes nothing",async()=>{
 const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official"),original=await Bun.file(resolve(root,"cube-advanced-brep.ifc")).text(),controller=new AbortController();
 await expect(readIfcAuthoredCapWorld(original,181n,115n,{signal:controller.signal,current(){},axes:{axis:2,transverse:1,plane:0}})).rejects.toThrow();
 const source=await fixture();let calls=0;await expect(readIfcAuthoredCapWorld(source,1001n,172n,{signal:controller.signal,current(){if(++calls>3)throw Error("superseded")},axes:{axis:2,transverse:1,plane:0}})).rejects.toThrow("superseded");expect(calls).toBeGreaterThan(3);
});
