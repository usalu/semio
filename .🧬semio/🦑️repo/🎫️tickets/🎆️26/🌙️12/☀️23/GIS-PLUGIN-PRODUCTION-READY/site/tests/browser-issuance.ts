import assert from "node:assert/strict";
import { rootCommandFreshCapabilitiesV1 } from "../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🌱️birth/🟦️.ts";
import { rootDevBrowserFreshCapabilitiesV1 } from "../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🟦️.ts";
for(const argv of [["dev","browser-assets","release"],["dev","browser-build","gis2d","release"],["dev","browser-build","2d-test","prototype"],["dev","browser-tools","three"]]){
 const result=await rootCommandFreshCapabilitiesV1(process.cwd(),argv,{});
 assert.deepEqual(result.arguments,["repo",...argv]); assert.deepEqual(result.selection,["repo",...argv]);
 assert.deepEqual(result.launches,[["repo",...argv]]); assert.equal(result.buildMode,argv[1]==="browser-tools"?"prototype":argv.at(-1)); assert.ok(result.native);
}
await assert.rejects(rootCommandFreshCapabilitiesV1(process.cwd(),["dev","browser-assets","release"],{SEMIO_BUILD_MODE:"prototype"}));
for(const variant of ["bad-", "bad--name", "-bad"]) assert.equal(await rootDevBrowserFreshCapabilitiesV1(process.cwd(),["dev","browser-build",variant,"release"],{}),null);
console.log("browser Original issuance verified");
