/** 🧪️ Independently checks the observed grant against the authored schema. */
import Ajv from "ajv";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
const schema=JSON.parse(readFileSync(resolve(process.cwd(),"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json"),"utf8"));
const validate=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/Grant"});
const record=JSON.parse(readFileSync(0,"utf8"));
if(!validate(record)){console.error(JSON.stringify(validate.errors));process.exit(1);}
console.log("valid");
