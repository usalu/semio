import {expect,test} from "bun:test";
import {resolve} from "node:path";
import cases from "./ifc-polygonal-type-cases.json";
import Ajv from "ajv/dist/2020";
import schema from "./ifc-polygonal-type.schema.json";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
if(process.env.IFC_POLYGONAL_TYPE_OVERLAY==="1")(await import("./ifc-polygonal-type-overlay.ts")).register();
const {parseIfc4x3Step}=await import(resolve(root,"🚪️io/step.ts"));
const {previewIfc4x3Type}=await import(resolve(root,"🚪️io/type-preview.ts"));
const {text}=await import("./ifc-polygonal-type-fixture.ts");
test("polygonal type map preserves represented local coordinates and shifted origin",async()=>{
 const snapshot=await parseIfc4x3Step(text),before=structuredClone(snapshot),out=await previewIfc4x3Type(snapshot,4003n);
 expect(out.artifact).toHaveLength(1);const mesh=out.artifact![0]!;expect(mesh.entityId).toBe(27n);expect(mesh.mapId).toBe(4002n);expect(mesh.mappingOrigin.slice(12,15)).toEqual(cases.origin);
 for(let i=0;i<3;i++){expect(Math.min(...mesh.positions.map((p:any)=>p[i]))).toBeCloseTo(cases.min[i]!,8);expect(Math.max(...mesh.positions.map((p:any)=>p[i]))).toBeCloseTo(cases.max[i]!,8);}let volume=0;for(let i=0;i<mesh.indices.length;i+=3){const [a,b,c]=mesh.indices.slice(i,i+3).map((j:number)=>mesh.positions[j]!);volume+=(a![0]*(b![1]*c![2]-b![2]*c![1])+a![1]*(b![2]*c![0]-b![0]*c![2])+a![2]*(b![0]*c![1]-b![1]*c![0]))/6;}expect(Math.abs(volume)).toBeCloseTo(6500,5);expect(snapshot).toEqual(before);
});
test("polygonal type preview cancellation",async()=>{const c=new AbortController();c.abort();await expect(previewIfc4x3Type(await parseIfc4x3Step(text),4003n,{signal:c.signal})).rejects.toThrow();});

test("polygonal type preview refuses exhausted grant",async()=>{const out=await previewIfc4x3Type(await parseIfc4x3Step(text),4003n,{maxValues:16});expect(out.fidelity).toBe("unsupported");expect(out.artifact?.length??0).toBe(0);});

test("neutral vectors conform to schema",()=>{const valid=new Ajv({strict:true}).compile(schema);expect(valid(cases)).toBe(true);expect(valid({...cases,unexpected:true})).toBe(false);});
