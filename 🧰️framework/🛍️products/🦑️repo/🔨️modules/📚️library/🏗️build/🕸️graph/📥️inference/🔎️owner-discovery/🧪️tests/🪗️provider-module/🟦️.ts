/** 🪗️ Contract: a catalog provider module is imported from the captured image root when a captured implementation runs, so a project snapshot elsewhere never reaches the captured loader, and from the project source otherwise.
 * @see ../../🟨️.mjs `catalogProviderModuleV1` */
import {expect,test} from "bun:test";
import {pathToFileURL} from "node:url";
import Ajv from "ajv";
import {catalogProviderModuleV1} from "../../🟨️.mjs";
import fixture from "./🔣️.json";
import schema from "./🧬️schema/🔣️.json";

test("catalog provider modules resolve under the captured image root and agree with the platform file URL codec",()=>{
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
 for(const row of fixture.cases){
  const actual=catalogProviderModuleV1(row.path,row.workspaceRoot,row.capturedRoot===null?undefined:{root:row.capturedRoot});
  expect(actual,row.name).toBe(row.expected);
  expect(new URL(pathToFileURL(actual).href).pathname,row.name).toBe(new URL(pathToFileURL(row.expected).href).pathname);
 }
});
