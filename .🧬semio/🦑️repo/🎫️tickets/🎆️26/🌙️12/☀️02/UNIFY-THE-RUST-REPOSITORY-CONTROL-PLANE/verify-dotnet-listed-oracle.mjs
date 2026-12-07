/** 🧪 Validate listed SDK vectors against the retained ECMAScript probe and Ajv. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
const [root, ajv] = process.argv.slice(2);
const ticket = new URL("./dotnet-listed-probe-vectors.json",import.meta.url);
const cases=JSON.parse(readFileSync(ticket,"utf8"));
const setup=JSON.parse(readFileSync(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧰️tool-setup/🔣️.json"),"utf8"));
const row=setup.tools.find(row=>row.id==="dotnet");
assert.equal(row.probe.mode,"listed");
const {default:Ajv}=await import(pathToFileURL(ajv).href);
const valid=new Ajv({strict:true}).compile({type:"object",required:["cases"],additionalProperties:false,properties:{cases:{type:"array",minItems:1,items:{type:"object",required:["pin","output","found"],additionalProperties:false,properties:{pin:{type:"string"},output:{type:"string"},found:{type:["string","null"]}}}}}});
assert.ok(valid(cases),JSON.stringify(valid.errors));
for(const v of cases.cases){
 const escaped=[...v.pin].map(c=>".*+?^${}()|[]".includes(c)||c.charCodeAt(0)===92?String.fromCharCode(92)+c:c).join("");
 assert.equal(new RegExp(row.probe.pattern.replace("{pin}",escaped),"mu").exec(v.output)?.[1]??null,v.found,JSON.stringify(v));
}
console.log(JSON.stringify({cases:cases.cases.length,tool:row.id}));
