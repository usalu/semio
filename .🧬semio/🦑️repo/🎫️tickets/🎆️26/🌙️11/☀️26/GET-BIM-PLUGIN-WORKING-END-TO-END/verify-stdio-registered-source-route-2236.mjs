import {plugin} from "bun";
import {readFileSync as r} from "node:fs";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import assert from "node:assert/strict";
import Ajv from "ajv";
import "./verify-native-launch-overlay-2231.mjs";
const workspace=process.cwd(),t=import.meta.dir,stage=join(t,"🗑️generated","stdio-test-file-pool-schema-2236");
const sha=x=>new Bun.CryptoHasher("sha256").update(x).digest("hex"),b=r(join(stage,"manifest.json"));assert.equal(sha(b),"3212a331f1a47c2d24ccdeb83497250170d47ecbff27cf2d7785b07e42565b4c");
const [[p,pre,post]]=JSON.parse(b),schemaPath=resolve(p),src=r(join(stage,"objects",post));assert.equal(sha(r(schemaPath)),pre);assert.equal(sha(src),post);
const schema=JSON.parse(src);
let loaded=false;
plugin({name:"guarded Stdio test policy schema",setup(build){build.onLoad({filter:/🔬️test-file\/🧬️schema\/🔣️\.json$/u},({path})=>{if(path!==schemaPath)return undefined;loaded=true;return {loader:"object",exports:{default:schema}};});}});
const code="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🟦️.ts";
const {readTestFileTablesV1,routeTestFilesEachV1,readTestFilePolicyV1}=await import(pathToFileURL(resolve(code)).href);
const policy=readTestFilePolicyV1();
assert.equal(loaded,true);
const ajv=new Ajv({strict:false,validateSchema:false});
const validate=ajv.compile(schema.definitions.Policy.properties.pool);
const negatives=[{...policy.pool,tickMs:0},{...policy.pool,concurrency:1.5},{...policy.pool,variables:{jobs:"bad-name",progress:"SEMIO_TEST_FILE_PROGRESS"}},{...policy.pool,unexpected:true}];
assert.equal(validate(policy.pool),true);
for(const pool of negatives){assert.equal(validate(pool),false);assert.throws(()=>readTestFilePolicyV1({...policy,pool}),/test-file-policy-invalid/);}
const missing={...policy};delete missing.pool;assert.throws(()=>readTestFilePolicyV1(missing),/test-file-policy-invalid/);
const root="🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🏠️bim";
const paths=[root+"/🧪️tests/🗂️registered-surfaces/🦀️.rs",root+"/🧪️tests/🏗️ifc-round-trip/🦀️.rs"];
const result=routeTestFilesEachV1(workspace,paths,readTestFileTablesV1(workspace,policy),policy);
assert.deepEqual(result.refusals,[]);
assert.equal(result.routes.length,2);
for(const [i,route] of result.routes.entries()){
 assert.equal(route.runner,"cargo-test");assert.equal(route.mode,"cargo");assert.equal(route.file,paths[i]);
 const text=JSON.stringify(route);assert.ok(text.includes("semio-hub-stdio-bim"));assert.ok(text.includes(i===0?"registered_surfaces":"ifc_round_trip"));console.log(text);
}
console.log(JSON.stringify({poolAccepted:true,negatives:negatives.length+1,routeCount:2}));
