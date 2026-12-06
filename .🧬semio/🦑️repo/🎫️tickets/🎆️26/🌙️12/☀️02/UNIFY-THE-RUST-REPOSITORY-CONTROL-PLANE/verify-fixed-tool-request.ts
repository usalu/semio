import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
const root=process.cwd();
const read=(path:string)=>JSON.parse(readFileSync(resolve(root,path),"utf8"));
const base="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity";
const {sizeHostRequestV1}=await import(pathToFileURL(resolve(root,base,"📏️decision/🟦️.ts")).href);
const cases=read(base+"/📏️decision/🧭️run/🧪️tests/fixed-tools.json");
const schema=read(base+"/🧬️schema/🔣️.json");
const Ajv=require(resolve(root,"node_modules/ajv/dist/ajv.js")).default;
const valid=new Ajv({allowUnionTypes:true}).addSchema(schema).compile({$ref:schema.$id+"#/definitions/Request"});
const policy=read("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json").hostCapacity;
for(const row of cases){
 const fixed=policy.operations.some((op:{name:string,shape:string})=>op.name===row.operation && op.shape==="fixed") && Object.hasOwn(policy.kinds,row.kind);
 assert.equal(fixed,row.result!==null);
 if(!fixed)continue;
 const req=sizeHostRequestV1(policy,{id:"fixture-tool",operation:row.operation,kinds:[row.kind],host:{totalMegabytes:row.total??65536},environment:{[schema.definitions.Protocol.const.priorityEnvironment]:row.priority}});
 assert(valid(req),JSON.stringify(valid.errors));assert.equal(req.fixedMegabytes,row.fixed);assert.equal(req.cpuPerJob,row.cpu);assert.equal(req.priority,row.result);
 assert.equal(req.minimumMegabytes??null,row.minimum??null);assert.equal(req.prerequisite===true,row.prerequisite===true);
}
console.log(JSON.stringify({cases:cases.length,ajv:true}));
