import { readFileSync } from "node:fs";
import Ajv from "ajv";
const rows=JSON.parse(readFileSync(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/BLOCK-PLUGIN-END-TO-END/picker-fixed-text.json","utf8"));
const valid=new Ajv().compile({type:"object",required:["kind","input","expected"],additionalProperties:false,properties:{kind:{enum:["decimal","revision","id"]},input:{type:"string"},expected:{type:"string"}}});
for(const r of rows){if(!valid(r))throw new Error("schema");const actual=r.kind==="decimal"?BigInt(r.input).toString():r.kind==="revision"?Buffer.from(r.input,"hex").toString("hex"):Buffer.from(r.input,"ascii").toString("ascii");if(actual!==r.expected)throw new Error(r.kind);}
console.log(`Ajv/BigInt/Buffer validate ${rows.length} fixed text vectors`);
