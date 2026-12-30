import {test,expect} from "bun:test";
import {readFile} from "node:fs/promises";
import {createHash} from "node:crypto";
import {resolve} from "node:path";
import {Vector3,Matrix4} from "three";
import Ajv from "ajv/dist/2020";
import data from "./ifc-linear-fallback-cases.json";
import schema from "./ifc-linear-fallback.schema.json";
if(process.env.IFC_LINEAR_FALLBACK_OVERLAY==="1")(await import("./ifc-linear-fallback-overlay.ts")).register();
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const {parseIfc4x3Step}=await import(resolve(root,"🚪️io/step.ts"));
const {extractIfc4x3Triangles,IfcGeometryGraph}=await import(resolve(root,"🚪️io/geometry.ts"));
const source=await readFile(resolve(root,"🧪️fixtures/official/linear-placement-of-signal.ifc"),"utf8");
test("authored signal placement admits preview only with owner finding",async()=>{
 const snapshot=await parseIfc4x3Step(source),before=structuredClone(snapshot),out=await extractIfc4x3Triangles(snapshot);
 const finding=out.diagnostics.find(x=>x.code==="geometry.linear-placement-fallback"&&x.entityIds[0]===3020n);
 expect(finding?.entityIds).toEqual([3020n,3021n,6303n]);
 expect(out.artifact?.some(x=>x.productId===3020n)).toBe(true);
 const product=snapshot.entities.find(x=>x.id===3020n)!;
 const steps=IfcGeometryGraph.placementValiditySteps(snapshot,[product.args[5]]); let result=steps.next(); while(!result.done)result=steps.next(); expect(result.value).toEqual([false]);
 expect(snapshot).toEqual(before);
 const bytes=await readFile(resolve(root,"🧪️fixtures/official/linear-placement-of-signal.ifc"));
 expect(createHash("sha256").update(bytes).digest("hex")).toBe("3c6b97f7a82f1a1d114233702e876f387a03701be0d8a621685e5773ce664c97");
},30000);


test("analytic straight alignment and Three mapped vertex agree with actual world mesh",async()=>{
 expect(new Ajv({strict:true}).compile(schema)(data)).toBe(true);
 const [x,y,z]=data.origin,[c,s]=data.tangent;
 const origin=new Vector3(x+data.station*c-data.lateral*s,y+data.station*s+data.lateral*c,z+data.vertical);
 expect(origin.distanceTo(new Vector3(...data.expected))).toBeLessThan(1e-8);
 const world=new Matrix4().makeBasis(new Vector3(c,s,0),new Vector3(-s,c,0),new Vector3(0,0,1)).setPosition(origin);
 const map=new Matrix4().makeBasis(new Vector3(0,-1,0),new Vector3(1,0,0),new Vector3(0,0,1));
 const expected=new Vector3(...data.mappedVertex).applyMatrix4(map).applyMatrix4(world);
 const out=await extractIfc4x3Triangles(await parseIfc4x3Step(source));
 const mesh=out.artifact?.find(x=>x.productId===3020n&&x.entityId===1140n);
 expect(mesh).toBeDefined();
 expect(new Vector3(...mesh!.positions[0]!).distanceTo(expected)).toBeLessThan(1e-8);
 expect(out.diagnostics.filter(x=>x.code==="geometry.linear-placement-fallback")).toHaveLength(25);
},30000);
test("nonidentity parent composes once and source remains unchanged",async()=>{
 const changed=source.replace(/#2272\s*=\s*IFCAXIS2PLACEMENT3D\(#15,\s*#2270,\s*#2271\);/,"#2272=IFCAXIS2PLACEMENT3D(#999999,#2270,#2271);").replace(/ENDSEC;\s*END-ISO-10303-21;/,"#999999=IFCCARTESIANPOINT((4.,5.,6.));\nENDSEC;\nEND-ISO-10303-21;");
 expect(changed).not.toBe(source);
 const out=await extractIfc4x3Triangles(await parseIfc4x3Step(changed));
 const mesh=out.artifact?.find(x=>x.productId===3020n&&x.entityId===1140n);
 const base=await extractIfc4x3Triangles(await parseIfc4x3Step(source));
 const original=base.artifact?.find(x=>x.productId===3020n&&x.entityId===1140n);
 expect(mesh).toBeDefined(); expect(original).toBeDefined();
 expect(new Vector3(...mesh!.positions[0]!).sub(new Vector3(...original!.positions[0]!)).distanceTo(new Vector3(4,5,6))).toBeLessThan(1e-8);
},30000);
test("missing fallback or parent, cycles, and degenerate axes refuse",async()=>{
 const variants=[
 source.replace(/#3021\s*=\s*IFCLINEARPLACEMENT\(#2279,\s*#3022,\s*#6303\);/,"#3021=IFCLINEARPLACEMENT(#2279,#3022,$);"),
 source.replace(/#3021\s*=\s*IFCLINEARPLACEMENT\(#2279,\s*#3022,\s*#6303\);/,"#3021=IFCLINEARPLACEMENT($,#3022,#6303);"),
 source.replace(/#3021\s*=\s*IFCLINEARPLACEMENT\(#2279,\s*#3022,\s*#6303\);/,"#3021=IFCLINEARPLACEMENT(#2279,#3022,#6302);"),
 source.replace(/#3022\s*=\s*IFCAXIS2PLACEMENTLINEAR\(#3023,\s*\$,\s*\$\);/,"#3022=IFCAXIS2PLACEMENTLINEAR(#6302,$,$);"),
 source.replace(/#2279\s*=\s*IFCLOCALPLACEMENT\(#2274,\s*#2282\);/,"#2279=IFCLOCALPLACEMENT(#2279,#2282);"),
 source.replace(/#6305\s*=\s*IFCDIRECTION\(\([^;]*\)\);/,"#6305=IFCDIRECTION((0.939398720423267,0.342826550995001,0.));")
 ];
 for(const text of variants){expect(text).not.toBe(source);const out=await extractIfc4x3Triangles(await parseIfc4x3Step(text));expect(out.artifact?.some(x=>x.productId===3020n)??false).toBe(false);expect(out.diagnostics.some(x=>x.code==="geometry.linear-placement-fallback"&&x.entityIds[0]===3020n)).toBe(false);}
},30000);
test("placement evaluation remains cancellable under its shared grant",async()=>{
 const snapshot=await parseIfc4x3Step(source),controller=new AbortController();let reached=false;
 await expect(extractIfc4x3Triangles(snapshot,{batchSize:1,signal:controller.signal,progress:(x:any)=>{if(x.phase==="placements"){reached=true;controller.abort();}}})).rejects.toThrow();
 expect(reached).toBe(true);
 const limited=await extractIfc4x3Triangles(snapshot,{maxValues:16});expect(limited.artifact?.some(x=>x.productId===3020n)??false).toBe(false);
},30000);
