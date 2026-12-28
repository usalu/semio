import { expect,test } from "bun:test";
import Ajv from "ajv/dist/2020";
import { readFile } from "node:fs/promises";
import cases from "./edition-spatial-cases.json";
import schema from "./edition-spatial.schema.json";
import { decodeIfc4 } from "../../../../4️⃣4/🪆️subsets/✳️any/🚪️io/🟦️.ts";
import { decodeIfc2x3 } from "../../../../🔖️2x3/🪆️subsets/🧱️base/🚪️io/🟦️.ts";
import { projectEarlierIfcSpatial } from "./edition-spatial.ts";
test("edition hierarchy vectors use a closed schema",()=>expect(new Ajv({strict:true}).compile(schema)(cases)).toBe(true));
for(const row of cases.cases)test(row.edition+" uses native declarations for aggregates, nesting and containment",async()=>{
 const original=await readFile(row.fixture,"utf8"),source=original.replace(/ENDSEC;\s*END-ISO-10303-21;/u,row.additions.join("\n")+"\nENDSEC;\nEND-ISO-10303-21;"),model=row.edition==="IFC4"?decodeIfc4(source):decodeIfc2x3(source);
 const index=projectEarlierIfcSpatial(row.edition as "IFC4"|"IFC2X3",model);
 for(const [id,parent] of row.parents){expect(index.parentById.get(id!)).toBe(parent);expect(index.childrenById.get(parent!)?.includes(id!)).toBe(true);}
 expect(()=>projectEarlierIfcSpatial(row.edition as "IFC4"|"IFC2X3",model,()=>{throw Error("cancel");})).toThrow("cancel");
});
