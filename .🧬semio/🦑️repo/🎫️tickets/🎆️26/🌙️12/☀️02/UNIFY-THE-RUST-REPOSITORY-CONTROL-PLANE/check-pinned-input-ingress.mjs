import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {join} from "node:path";
import {pathToFileURL} from "node:url";

const [root,packages]=process.argv.slice(2);
const {default:Ajv}=await import(pathToFileURL(join(packages,"ajv/dist/ajv.js")).href);
const load=async path=>JSON.parse(await readFile(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build",path),"utf8"));
const schema=await load("📥️inputs/⌨️command/ingress.json");
const pin=await load("🧬️schema/📥️pin.json");
const corpus=await load("📥️inputs/⌨️command/ingress-cases.json");
const ajv=new Ajv({strict:false});
ajv.addSchema(pin,new URL(schema.properties.pin.$ref,schema.$id).href);
const validate=ajv.compile(schema);
const policy=schema.definitions.Policy.const;
const sample={target:"app:build",pin:{path:corpus.base[policy.path],digest:corpus.base[policy.digest]}};
for(const row of corpus.cases.filter(row=>row.target!==null)){
 assert.equal(validate({...sample,target:row.target}),true);
}
for(const value of [
 {...sample,target:"app"}, {...sample,target:"app::debug"}, {...sample,target:"app:build:dev:extra"},
 {...sample,target:"app:build option"}, {...sample,pin:{...sample.pin,digest:"abc"}},
 {...sample,pin:{...sample.pin,forged:true}}, {...sample,forged:true},
])assert.equal(validate(value),false);
console.log("Pinned Inputs contract: 3 accepted and 7 rejected Ajv observations");
