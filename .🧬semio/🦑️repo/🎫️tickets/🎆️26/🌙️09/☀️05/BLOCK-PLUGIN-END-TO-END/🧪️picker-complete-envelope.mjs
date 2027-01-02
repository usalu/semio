import { readFileSync } from "node:fs"; import Ajv from "ajv";
const rows=JSON.parse(readFileSync(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/BLOCK-PLUGIN-END-TO-END/picker-complete-envelope.json","utf8"));
const validate=new Ajv().compile({type:"object",additionalProperties:false,required:["preview","published"],properties:{preview:{type:"boolean"},published:{type:"boolean"}}});
for(const r of rows) if(validate(r.value)!==r.valid)throw Error(r.name);console.log(`Ajv validates ${rows.length} strict Complete envelopes`);
