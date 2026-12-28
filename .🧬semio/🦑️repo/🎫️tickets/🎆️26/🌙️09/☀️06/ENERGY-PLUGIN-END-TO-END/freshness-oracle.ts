/** 🧪️ Independently checks the freshness fixture using JSON Schema equality. */
import {readFileSync} from "node:fs";
import Ajv from "ajv";
const cases=JSON.parse(readFileSync(process.argv[2]!,"utf8"));const ajv=new Ajv();
for(const c of cases){const schema={type:"object",required:["state","revision","current"],properties:{state:{const:"complete"},revision:{const:c.base},current:{const:c.recorded}},additionalProperties:true};const actual=c.recorded!==null&&ajv.compile(schema)(c);if(actual!==c.expected)throw Error(c.name);}
console.log("Freshness fixture: all cases pass the independent JSON Schema oracle.");
