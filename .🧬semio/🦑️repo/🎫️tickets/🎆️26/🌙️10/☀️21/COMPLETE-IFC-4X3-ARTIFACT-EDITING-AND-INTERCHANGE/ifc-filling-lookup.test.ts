import {expect,test} from "bun:test";
import Ajv from "ajv";
import {readFile} from "node:fs/promises";
import cases from "./ifc-filling-lookup-cases.json";
import schema from "./ifc-filling-lookup.schema.json";
const root=`${process.cwd()}/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any`;
const {parseIfc4x3Step}=await import(`${root}/🚪️io/step.ts`),{drainIfcIoSteps}=await import(`${root}/🚪️io/control.ts`),author=await import(`${root}/🧬️schema/🏗️authoring/wall.ts`);
test("selected filling resolves to its exact authenticated opening and physical limits",async()=>{
 expect(new Ajv().compile(schema)(cases)).toBe(true);
 for(const row of cases){const source=await parseIfc4x3Step(await readFile(new URL(`./🗑️generated/ifc-${row.kind}-filled.ifc`,import.meta.url),"utf8"));const expected={hostId:BigInt(row.hostId),openingId:BigInt(row.openingId),fillingId:BigInt(row.fillingId),relationId:BigInt(row.relationId),thickness:row.thickness,maximumThickness:row.maximumThickness};expect(drainIfcIoSteps(author.inspectIfc4x3FillingThicknessSteps(source,{fillingId:expected.fillingId}))).toEqual(expected);expect(drainIfcIoSteps(author.inspectIfc4x3FillingThicknessSteps(source,{hostId:expected.hostId,openingId:expected.openingId}))).toEqual(expected);}
});
test("missing, ambiguous and malformed relation membership refuse",async()=>{
 const original=await parseIfc4x3Step(await readFile(new URL("./🗑️generated/ifc-window-filled.ifc",import.meta.url),"utf8")),query={fillingId:49n};
 expect(drainIfcIoSteps(author.inspectIfc4x3FillingThicknessSteps(original,{fillingId:999n}))).toBeUndefined();
 const duplicate=structuredClone(original),extra=structuredClone(duplicate.entities.find((e:{id:bigint})=>e.id===50n));extra.id=999n;duplicate.entities.push(extra);expect(drainIfcIoSteps(author.inspectIfc4x3FillingThicknessSteps(duplicate,query))).toBeUndefined();
 const malformed=structuredClone(original);malformed.entities.find((e:{id:bigint})=>e.id===50n).args.push({kind:"unset"});expect(drainIfcIoSteps(author.inspectIfc4x3FillingThicknessSteps(malformed,query))).toBeUndefined();
 const wrong=structuredClone(original);wrong.entities.find((e:{id:bigint})=>e.id===50n).args[4]={kind:"reference",value:49n};expect(drainIfcIoSteps(author.inspectIfc4x3FillingThicknessSteps(wrong,query))).toBeUndefined();
 const complex=structuredClone(original);complex.entities.find((e:{id:bigint})=>e.id===50n).complex=[{name:"IFCRELFILLSELEMENT",args:[]}];expect(drainIfcIoSteps(author.inspectIfc4x3FillingThicknessSteps(complex,query))).toBeUndefined();
});
test("direct lookup retains metre units in a rotated millimetre project and yields",async()=>{
 const source=await parseIfc4x3Step(await readFile(new URL("./🗑️generated/ifc-window-mm-before.ifc",import.meta.url),"utf8"));
 expect(drainIfcIoSteps(author.inspectIfc4x3FillingThicknessSteps(source,{fillingId:49n}))).toEqual({hostId:21n,openingId:33n,fillingId:49n,relationId:50n,thickness:0.03,maximumThickness:0.4});
 const iterator=author.inspectIfc4x3FillingThicknessSteps(source,{fillingId:49n});expect(iterator.next().done).toBe(false);iterator.return(undefined);
});
