import {expect,test} from "bun:test";
import {resolve} from "node:path";
import Ajv from "ajv/dist/2020";
import cases from "./ifc-revolved-type-cases.json";
import schema from "./ifc-revolved-type.schema.json";
import {makeTypeRevolve} from "./ifc-revolved-type-fixture.ts";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
if(process.env.IFC_REVOLVED_TYPE_OVERLAY==="1")(await import("./ifc-revolved-type-overlay.ts")).register();
const {parseIfc4x3Step}=await import(resolve(root,"🚪️io/step.ts")), {previewIfc4x3Type}=await import(resolve(root,"🚪️io/type-preview.ts"));
for(const unit of ["radian","degree"] as const)test(unit+" full turn at 12 segments",async()=>{const snapshot=await parseIfc4x3Step(await makeTypeRevolve(unit)),before=structuredClone(snapshot),out=await previewIfc4x3Type(snapshot,33n,{curveSampling:{relativeChordError:.035,maxSegments:12}});expect(out.artifact).toHaveLength(1);const mesh=out.artifact![0]!;expect(mesh.entityId).toBe(13n);expect(mesh.mapId).toBe(32n);expect(mesh.mappingOrigin.slice(12,15)).toEqual(cases.origin);for(let i=0;i<3;i++){expect(Math.min(...mesh.positions.map((p:any)=>p[i]))).toBeCloseTo(cases.min[i]!,8);expect(Math.max(...mesh.positions.map((p:any)=>p[i]))).toBeCloseTo(cases.max[i]!,8);}let volume=0;for(let i=0;i<mesh.indices.length;i+=3){const [a,b,c]=mesh.indices.slice(i,i+3).map((j:number)=>mesh.positions[j]!);volume+=(a![0]*(b![1]*c![2]-b![2]*c![1])+a![1]*(b![2]*c![0]-b![0]*c![2])+a![2]*(b![0]*c![1]-b![1]*c![0]))/6;}expect(Math.abs(volume)).toBeCloseTo(cases.chordVolume,6);expect(mesh.indices.length/3).toBe(96);expect(snapshot).toEqual(before);});
test("overturn refuses",async()=>{const out=await previewIfc4x3Type(await parseIfc4x3Step(await makeTypeRevolve("over")),33n);expect(out.artifact?.length??0).toBe(0);expect(out.fidelity).toBe("unsupported");});
test("cancellation",async()=>{const c=new AbortController();c.abort();await expect(previewIfc4x3Type(await parseIfc4x3Step(await makeTypeRevolve()),33n,{signal:c.signal})).rejects.toThrow();});
test("neutral vector schema",()=>{const v=new Ajv({strict:true}).compile(schema);expect(v(cases)).toBe(true);expect(v({...cases,unexpected:1})).toBe(false);});

for(const mode of ["missing","duplicate"] as const)test(mode+" angle unit refuses",async()=>{
 const source=await makeTypeRevolve();
 const assignment="#7=IFCUNITASSIGNMENT((#6,#24));";
 expect(source.split(assignment)).toHaveLength(2);
 const changed=mode==="missing"
  ? source.replace(assignment,"#7=IFCUNITASSIGNMENT((#6));")
  : source.replace(assignment,"#7=IFCUNITASSIGNMENT((#6,#24,#25));")
     .replace("#24=IFCSIUNIT(*,.PLANEANGLEUNIT.,$,.RADIAN.);",
              "#24=IFCSIUNIT(*,.PLANEANGLEUNIT.,$,.RADIAN.);\n#25=IFCSIUNIT(*,.PLANEANGLEUNIT.,$,.RADIAN.);");
 const out=await previewIfc4x3Type(await parseIfc4x3Step(changed),33n);
 expect(out.fidelity).toBe("unsupported");
 expect(out.artifact).toBeUndefined();
 expect(out.diagnostics[0]?.message).toContain("plane angle unit");
});
