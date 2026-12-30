import assert from "node:assert/strict";
import Ajv2020 from "ajv/dist/2020.js";
import schema from "./wfc-reactor-owner.schema.json" with {type:"json"};
import cases from "./wfc-reactor-owner-cases.json" with {type:"json"};
const validate=new Ajv2020({strict:false}).compile(schema);assert.ok(validate(cases),JSON.stringify(validate.errors));
assert.equal(validate([{...cases[0],provenanceAuthorizes:true}]),false);
const u64=(x:unknown)=>typeof x==="string"&&/^(0|[1-9][0-9]*)$/.test(x)&&BigInt(x)<=18446744073709551615n;
const u32=(x:unknown)=>Number.isInteger(x)&&Number(x)>=0&&Number(x)<=4294967295;
const keys=(o:Record<string,unknown>,wanted:string[])=>Object.keys(o).sort().join()===wanted.sort().join();
function decode(o:any):unknown {
 if(!o||typeof o!=="object"||Array.isArray(o))return null;
 if(o.kind==="independent")return keys(o,["kind"])?o:null;
 if(o.kind==="toolRun")return keys(o,["kind","instance","run","generation","baseRevision"])&&u32(o.instance)&&u64(o.run)&&u32(o.generation)&&typeof o.baseRevision==="string"&&/^[0-9a-f]{64}$/.test(o.baseRevision)?o:null;
 if(o.kind==="mounted"){const origin=o.origin;const ok=origin===null||origin&&typeof origin==="object"&&!Array.isArray(origin)&&keys(origin,["activationGeneration","actionSequence"])&&u64(origin.activationGeneration)&&u64(origin.actionSequence);return keys(o,["kind","origin","operation","generation","instance"])&&ok&&u64(o.operation)&&u64(o.generation)&&u32(o.instance)?o:null;}
 return null;
}
for(const row of cases){assert.deepEqual(decode(row.wireOwner),row.expectedOwner,row.id);assert.equal(row.provenanceAuthorizes,false,row.id)}
console.log(JSON.stringify({cases:cases.length,ingress:[...new Set(cases.map(row=>row.ingress))],authorityFromWire:false}));
