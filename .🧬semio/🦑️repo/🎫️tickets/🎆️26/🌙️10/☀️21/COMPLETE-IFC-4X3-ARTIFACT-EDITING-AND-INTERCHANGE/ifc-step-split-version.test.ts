import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import Ajv from "ajv";
import cases from "./ifc-step-split-version-cases.json";
import schema from "./ifc-step-split-version.schema.json";
import {editionSource} from "./ifc-step-worker-transport-overlay.ts";
import {splitEditionSource} from "./ifc-step-split-version-overlay.ts";
const path=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition.ts");
const input=splitEditionSource(editionSource(readFileSync(path,"utf8"))),start=input.indexOf("function ifcWorkerUrl()"),end=input.indexOf("export type EarlierIfcEdition",start);
if(start<0||end<0)throw Error("version seam");
const fragment=input.slice(start,end).replace('new URL("./edition-worker.js",import.meta.url)','new URL("./edition-worker.js","https://example.test/")');
const js=new Bun.Transpiler({loader:"ts"}).transformSync(fragment);
class Unavailable extends Error{}
const make=new Function("document","IfcWorkerUnavailableError",js+";return ifcWorkerUrl") as (doc:unknown,error:unknown)=>()=>URL;
test("schema vectors require an explicit safe worker version",()=>{
 expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
 for(const row of cases){
  const read=make({documentElement:{dataset:row.marker===null?{}:{ifcWorkerVersion:row.marker}}},Unavailable);
  if(!row.accepted){expect(read).toThrow(Unavailable);continue}
  expect(read().href).toBe("https://example.test/edition-worker.js?v="+row.marker);
 }
});
