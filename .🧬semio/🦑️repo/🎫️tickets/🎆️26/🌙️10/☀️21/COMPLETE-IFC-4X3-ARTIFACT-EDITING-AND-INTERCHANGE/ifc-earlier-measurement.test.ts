import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import Ajv from "ajv/dist/2020";
import cases from "./ifc-earlier-measurement-cases.json";
import schema from "./ifc-earlier-measurement.schema.json";
const standards=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards");
test("earlier measurement vectors are closed",()=>expect(new Ajv({strict:true}).compile(schema)(cases)).toBe(true));
for(const row of cases)test(`${row.edition} ${row.mutation}`,async()=>{
 const {resolveEarlierMeasurement}=await import("./ifc-earlier-measurement-core.ts");
 const suffix=row.edition==="IFC4"?"4️⃣4/🪆️subsets/✳️any":"🔖️2x3/🪆️subsets/🧱️base",io=await import(resolve(standards,suffix,"🚪️io/🟦️.ts")),reader=await import(resolve(standards,suffix,"🧬️schema/📐️geometry/📖️reader/🟦️.ts"));
 let source=await readFile(row.fixture,"utf8"),project=source.split("\n").find(line=>/IFCPROJECT\s*\(/i.test(line))!;expect(project).toBeTruthy();
 const append=(line:string)=>{const end=/ENDSEC;\s*END-ISO-10303-21;/i;expect(end.test(source)).toBe(true);source=source.replace(end,line+"\nENDSEC;\nEND-ISO-10303-21;");};
 if(row.mutation==="missing-project")source=source.replace(project,project.replace(/IFCPROJECT/i,"IFCACTOR"));
 if(row.mutation==="duplicate-project")append(project.replace(/^#\d+/,"#9999999"));
 if(row.mutation==="missing-unit"){const edited=project.replace(/,#\d+\);\s*$/,",$);");expect(edited).not.toBe(project);source=source.replace(project,edited);}
 if(row.mutation==="unknown-context"){const next=source.replace(/(IFCSHAPEREPRESENTATION\s*\()#\d+/i,"$1#9999999");expect(next).not.toBe(source);source=next;append("#9999999=IFCCARTESIANPOINT((0.,0.,0.));");}
 if(row.mutation==="mapped")append("#9999998=IFCMAPPEDITEM($,$);");
 const model=row.edition==="IFC4"?io.decodeIfc4(source):io.decodeIfc2x3(source),graph=row.edition==="IFC4"?new reader.Ifc4GeometryGraph(model):new reader.Ifc2x3GeometryGraph(model.document);
 expect(await resolveEarlierMeasurement(graph)).toBe(row.scale??undefined);
});

test("distance vectors include overflow and underflow", async () => {
 const {measurementDistance} = await import("./ifc-earlier-measurement-distance.ts");
 const cases = (await import("./ifc-earlier-measurement-distance-cases.json")).default;
 const schema = (await import("./ifc-earlier-measurement-distance.schema.json")).default;
 expect(new Ajv({strict:true}).compile(schema)(cases)).toBe(true);
 for (const row of cases) expect(measurementDistance(row.start,row.end,row.scale)).toBe(row.metres ?? undefined);
 expect(measurementDistance([0,0,0],[1,0,0],undefined)).toBeUndefined();
});

test("bounded scan observes cancellation", async () => {
 const {resolveEarlierMeasurement} = await import("./ifc-earlier-measurement-core.ts");
 const io = await import(resolve(standards,"🔖️2x3/🪆️subsets/🧱️base/🚪️io/🟦️.ts"));
 const {Ifc2x3GeometryGraph} = await import(resolve(standards,"🔖️2x3/🪆️subsets/🧱️base/🧬️schema/📐️geometry/📖️reader/🟦️.ts"));
 const row = cases.find(row => row.edition === "IFC2X3" && row.mutation === "valid")!;
 const graph = new Ifc2x3GeometryGraph(io.decodeIfc2x3(await readFile(row.fixture,"utf8")).document);
 const controller = new AbortController(); let calls = 0;
 await expect(resolveEarlierMeasurement(graph, () => { calls++; controller.abort(); }, controller.signal)).rejects.toThrow();
 expect(calls).toBe(1);
});
