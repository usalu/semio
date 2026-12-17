import {readFileSync} from "node:fs";
import assert from "node:assert/strict";
import Ajv from "ajv";
const data=JSON.parse(readFileSync(".cache/rw/tree/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/🧱️ownership/📦️blob-pages/🧪️tests/🔣️.json","utf8"));
const schema=JSON.parse(readFileSync(".cache/rw/tree/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/🧱️ownership/📦️blob-pages/🧪️tests/🧬️schema/🔣️.json","utf8"));
const ajv=new Ajv({strict:true,allErrors:true});
const fixture=ajv.compile(schema);assert.equal(fixture(data),true,JSON.stringify(fixture.errors));
const receipt=ajv.compile({type:"object",additionalProperties:false,required:["index","hash"],properties:{index:{type:"integer",const:data.index},hash:{type:"string",const:data.hash}}});
for(const row of data.cases){let actual=false;try{actual=Boolean(receipt(JSON.parse(row.reply)));}catch{}assert.equal(actual,row.accepted,row.name);}
console.log(`Ajv receipt oracle: ${data.cases.length} fixture cases passed`);
