import {expect,test} from "bun:test";
import {resolve} from "node:path";
import Ajv from "ajv/dist/2020";
import cases from "./ifc-csg-type-cases.json";
import schema from "./ifc-csg-type.schema.json";
import {text,booleanText,reflectedText} from "./ifc-csg-type-fixture.ts";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
if(process.env.IFC_CSG_TYPE_OVERLAY==="1")(await import("./ifc-csg-type-overlay.ts")).register();
const {parseIfc4x3Step}=await import(resolve(root,"🚪️io/step.ts")), {previewIfc4x3Type}=await import(resolve(root,"🚪️io/type-preview.ts"));
test("official CSG block type map",async()=>{const snapshot=await parseIfc4x3Step(text),before=structuredClone(snapshot),out=await previewIfc4x3Type(snapshot,4003n);expect(out.artifact).toHaveLength(1);const mesh=out.artifact![0]!;expect(mesh.entityId).toBe(1021n);expect(mesh.mapId).toBe(4002n);expect(mesh.mappingOrigin.slice(12,15)).toEqual(cases.origin);for(let i=0;i<3;i++){expect(Math.min(...mesh.positions.map((p:any)=>p[i]))).toBeCloseTo(cases.min[i]!,8);expect(Math.max(...mesh.positions.map((p:any)=>p[i]))).toBeCloseTo(cases.max[i]!,8);}let volume=0;for(let i=0;i<mesh.indices.length;i+=3){const [a,b,c]=mesh.indices.slice(i,i+3).map((j:number)=>mesh.positions[j]!);volume+=(a![0]*(b![1]*c![2]-b![2]*c![1])+a![1]*(b![2]*c![0]-b![0]*c![2])+a![2]*(b![0]*c![1]-b![1]*c![0]))/6;}expect(Math.abs(volume)).toBeCloseTo(cases.volume,8);expect(snapshot).toEqual(before);});
test("unsupported CSG tree refuses",async()=>{const bad=text.replace("#1021= IFCCSGSOLID(#1022);","#1021= IFCCSGSOLID(#4000);");expect(bad).not.toBe(text);const out=await previewIfc4x3Type(await parseIfc4x3Step(bad),4003n);expect(out.artifact?.length??0).toBe(0);expect(out.diagnostics.length).toBeGreaterThan(0);});
test("cancellation",async()=>{const c=new AbortController();c.abort();await expect(previewIfc4x3Type(await parseIfc4x3Step(text),4003n,{signal:c.signal})).rejects.toThrow();});
test("exhausted grant",async()=>{const out=await previewIfc4x3Type(await parseIfc4x3Step(text),4003n,{maxValues:16});expect(out.fidelity).toBe("unsupported");expect(out.artifact?.length??0).toBe(0);});
test("neutral schema",()=>{const v=new Ajv({strict:true}).compile(schema);expect(v(cases)).toBe(true);expect(v({...cases,unexpected:1})).toBe(false);});

if(process.env.IFC_R174_BOOLEAN_BASELINE==="1")test("Boolean CSG root is diagnosed unsupported",async()=>{const out=await previewIfc4x3Type(await parseIfc4x3Step(booleanText),4003n);expect(out.artifact?.length??0).toBe(0);expect(out.diagnostics.some((d:any)=>d.code==="geometry.type-unsupported-item"&&d.severity==="warning")).toBe(true);});

test("nested reflected CSG preserves signed winding",async()=>{const base=await previewIfc4x3Type(await parseIfc4x3Step(text),4003n),mirror=await previewIfc4x3Type(await parseIfc4x3Step(reflectedText),4003n);expect(mirror.artifact).toHaveLength(1);const signed=(mesh:any)=>{let v=0;for(let i=0;i<mesh.indices.length;i+=3){const [a,b,c]=mesh.indices.slice(i,i+3).map((j:number)=>mesh.positions[j]);v+=(a[0]*(b[1]*c[2]-b[2]*c[1])+a[1]*(b[2]*c[0]-b[0]*c[2])+a[2]*(b[0]*c[1]-b[1]*c[0]))/6;}return v;};expect(signed(mirror.artifact![0])).toBeCloseTo(signed(base.artifact![0]),8);expect(mirror.artifact![0].positions[0]![0]).toBeCloseTo(-base.artifact![0].positions[0]![0],8);});
