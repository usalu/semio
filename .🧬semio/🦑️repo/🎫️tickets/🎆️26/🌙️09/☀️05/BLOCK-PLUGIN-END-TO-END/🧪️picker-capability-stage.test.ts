import { expect, test } from "bun:test";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import Ajv from "ajv";
const root = resolve(import.meta.dir, "🗑️generated/picker-stage/tree");
const load = (name:string) => import(pathToFileURL(resolve(root,name)).href);
const { assertPickerPublishedCustodyV1 } = await load("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🪪️execution-lease/picker-capability.ts");
const cases = (await load("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️builder/📜️registration/🧪️tests/picker-capability.json")).default;
const schema = (await load("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🛂️descriptor-verification/🧬️schema/🔣️.json")).default;
const shape = new Ajv({strict:false}).compile(schema.$defs.PackageDescriptorV1.properties.pickerPublishedReceipts);
test("published capabilities require the exact custody address and version",()=>{
 for(const row of cases){
  const independent = row.published.every((item:any) => row.custody.some((candidate:any) => ["version","appId","windowKindId","actionId"].every(key => candidate[key] === item[key])));
  expect(independent).toBe(row.valid);
  if(row.valid) expect(()=>assertPickerPublishedCustodyV1(row.custody,row.published)).not.toThrow();
  else expect(()=>assertPickerPublishedCustodyV1(row.custody,row.published)).toThrow("picker-published.missing-custody");
  expect(shape(row.published)).toBe(row.name !== "different-version");
 }
});
