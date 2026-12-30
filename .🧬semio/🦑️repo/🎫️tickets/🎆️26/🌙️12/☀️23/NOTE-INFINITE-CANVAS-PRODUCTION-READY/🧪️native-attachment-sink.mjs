import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
const data=JSON.parse(readFileSync(new URL("./\u{1f9eb}\uFE0Fnative-attachment-sink.json",import.meta.url),"utf8"));
const schema={type:"object",required:["version","cases"],properties:{version:{const:1},cases:{type:"array",minItems:6,items:{type:"object",required:["name","source","steps","expected"],properties:{name:{type:"string"},source:{type:"string",pattern:"^(?:[A-Za-z0-9+/]{4})*(?:[A-Za-z0-9+/]{2}==|[A-Za-z0-9+/]{3}=)?$"},steps:{type:"array",items:{enum:["open","write","prepare","commit","cancel","cleanup-ok","cleanup-fail","replace-owner","focus-return","focus-away"]}},expected:{type:"object",required:["bytes","status","progress","cleanup","focus"]}}}}}};
const valid=new Ajv().compile(schema);assert(valid(data),JSON.stringify(valid.errors));
for(const c of data.cases){let progress=0,status="idle",cleanup="none",focus="outside",bytes=null,live=true,staged=false,prepared=false;const payload=Buffer.from(c.source,"base64");assert.equal(payload.toString("base64"),c.source);
 for(const step of c.steps){switch(step){case "open":status="running";staged=true;break;case "write":assert(staged&&status==="running");progress=payload.length;break;case "prepare":assert(staged&&progress===payload.length);prepared=true;break;case "replace-owner":live=false;break;case "commit":assert(prepared);if(live){status="delivered";bytes=payload.toString("base64");staged=false;}else{status="cancelled";cleanup="pending";}break;case "cancel":status="cancelled";cleanup="pending";break;case "cleanup-fail":assert(staged);status="unconfirmed";cleanup="pending";break;case "cleanup-ok":if(staged){staged=false;status="cancelled";cleanup="closed";}break;case "focus-return":focus="trigger";break;case "focus-away":focus="other";break;}}
 assert.deepEqual({bytes,status,progress,cleanup,focus},c.expected,c.name);
}console.log("Validated "+data.cases.length+" proposed attachment sink edge traces");
