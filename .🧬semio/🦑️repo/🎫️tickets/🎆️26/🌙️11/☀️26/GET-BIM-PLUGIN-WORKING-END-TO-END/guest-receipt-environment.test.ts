import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {rustCompileEnvironmentReferencesV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🕸️units/📦️package/🌱️environment/📖️references/🟦️.ts";
import fixture from "./guest-receipt-environment.json";
test("guest receipt uses runtime diagnostics without unowned compiler environment",()=>{
 const source=readFileSync(fixture.source,"utf8");
 expect(rustCompileEnvironmentReferencesV1({version:1,source,cfg:[],environment:{}})).toEqual(fixture.expected);
 expect(source).toContain(fixture.runtimeGuard);
 expect(source).not.toContain(fixture.forbidden);
});
