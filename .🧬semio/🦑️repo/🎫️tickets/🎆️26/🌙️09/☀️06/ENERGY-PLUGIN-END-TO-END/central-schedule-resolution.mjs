import Ajv from "ajv";
import {readFileSync} from "node:fs";
import {strict as assert} from "node:assert";
const data=JSON.parse(readFileSync(new URL("./central-schedule-resolution.json",import.meta.url),"utf8"));
const schema={type:"object",required:["cases"],additionalProperties:false,properties:{cases:{type:"array",items:{type:"object",required:["name","names","reference","result"],additionalProperties:false,properties:{name:{type:"string"},names:{type:"array",items:{type:"string"}},reference:{type:"string"},result:{type:["integer","null"]}}}}}};
assert.ok(new Ajv().validate(schema,data));
function id(name){const m=/^Schedule ([0-9]+)$/.exec(name);return m?Number(m[1]):null}
function resolve(names,reference){const match=names.filter(n=>n.toLowerCase()===reference.toLowerCase());if(match.length!==1)return null;const item=match[0],value=id(item);if(value===null)return null;if(names.filter(n=>id(n)===value).length!==1)return null;return value}
for(const c of data.cases) assert.equal(resolve(c.names,c.reference),c.result,c.name);
console.log(`Ajv and independent resolver checked ${data.cases.length} schedule identity cases`);
