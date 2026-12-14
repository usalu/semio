import {pathToFileURL} from "node:url";import {resolve} from "node:path";import assert from "node:assert/strict";
import "./verify-native-launch-overlay-2231.mjs";
const workspace=process.cwd();
const p="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🟦️.ts";
const {readTestFileTablesV1,routeTestFilesEachV1,readCheckoutTestFilePolicyV1}=await import(pathToFileURL(resolve(p)).href);
const root="🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🏠️bim";
const paths=[root+"/🧪️tests/🗂️registered-surfaces/🦀️.rs",root+"/🧪️tests/🏗️ifc-round-trip/🦀️.rs"];
const policy=readCheckoutTestFilePolicyV1(workspace);
const result=routeTestFilesEachV1(workspace,paths,readTestFileTablesV1(workspace,policy),policy);
assert.deepEqual(result.refusals,[]);
assert.equal(result.routes.length,2);
for(const [i,route] of result.routes.entries()){
 assert.equal(route.runner,"cargo-test");assert.equal(route.mode,"cargo");assert.equal(route.file,paths[i]);
 const text=JSON.stringify(route);assert.ok(text.includes("semio-hub-stdio-bim"));assert.ok(text.includes(i===0?"registered_surfaces":"ifc_round_trip"));console.log(text);
}