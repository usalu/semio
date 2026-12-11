import {test,expect} from "bun:test";
import {createScriptProcessEnvelope,withScriptProcessEnvelope} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {requireAdmittedBuildSourceBytesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🟦️.ts";

test("native original has no compiler-admitted parent Source",async()=>{
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:dev-native",maximumElapsedMilliseconds:10000},{},Date.now()),async original=>{
  expect(()=>requireAdmittedBuildSourceBytesV1(process.cwd(),process.cwd()+"/📜️script.ts",new Uint8Array(),original)).toThrow("Actual admitted parent Source selection required");
 });
});
