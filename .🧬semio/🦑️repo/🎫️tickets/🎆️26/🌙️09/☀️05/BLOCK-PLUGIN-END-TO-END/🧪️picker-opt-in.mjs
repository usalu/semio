import { readFileSync } from "node:fs";
import Ajv from "ajv";
const cases=JSON.parse(readFileSync(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/BLOCK-PLUGIN-END-TO-END/picker-opt-in-cases.json","utf8"));
const valid=new Ajv().compile({type:"object",additionalProperties:false,required:["first","replay","accepted","witness"],properties:{first:{type:"boolean"},replay:{type:"boolean"},accepted:{type:"boolean"},witness:{type:"boolean"}}});
for(const c of cases){if(!valid(c) || c.accepted !== (c.first === c.replay) || c.witness !== (c.accepted && c.first)) throw new Error(JSON.stringify(c));}
console.log(`Ajv validated ${cases.length} opt-in replay vectors`);
