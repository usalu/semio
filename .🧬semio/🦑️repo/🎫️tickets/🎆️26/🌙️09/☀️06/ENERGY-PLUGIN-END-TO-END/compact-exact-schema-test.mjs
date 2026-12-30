import Ajv from "ajv";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import assert from "node:assert/strict";
const root=import.meta.dirname, read=name=>JSON.parse(readFileSync(resolve(root,name),"utf8"));
const validate=new Ajv({allErrors:true}).compile(read("compact-exact.schema.json")), data=read("compact-exact.fixture.json");
assert.ok(validate(data),JSON.stringify(validate.errors));
for(const change of [x=>delete x.cases[0].hourly,x=>x.cases[0].hourly.pop(),x=>x.cases[0].fields.push({}),x=>x.cases[0].extra=0]){const sample=structuredClone(data);change(sample);assert.equal(validate(sample),false);}
console.log(`PASS Ajv ${data.cases.length} cases and four structural refusals`);
