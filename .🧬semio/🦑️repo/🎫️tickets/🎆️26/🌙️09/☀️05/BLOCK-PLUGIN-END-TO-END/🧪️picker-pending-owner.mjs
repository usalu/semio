import { readFileSync } from "node:fs"; import Ajv from "ajv";
const rows=JSON.parse(readFileSync(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/BLOCK-PLUGIN-END-TO-END/picker-pending-owner.json","utf8"));
const valid=new Ajv().compile({type:"object",required:["name","source","loan","phase","result","capture"],additionalProperties:false,properties:{name:{type:"string"},source:{enum:["same","foreign"]},loan:{enum:["same","foreign"]},phase:{enum:["complete","page"]},result:{enum:["accepted","refused"]},capture:{type:"boolean"}}});
for(const r of rows)if(!valid(r)||r.capture!==(r.source==="same"&&r.loan==="same"))throw Error(r.name);console.log(`Ajv validates ${rows.length} pending custody cases`);
