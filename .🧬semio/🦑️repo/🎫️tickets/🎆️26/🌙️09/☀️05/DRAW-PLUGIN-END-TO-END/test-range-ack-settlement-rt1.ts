/** 🧪 Verifies the dormant exact ACK settlement schema and original-token matcher. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { createRequire } from "node:module";
const source=readFileSync(resolve(".cache/rt1/tree/🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/🟦️.ts"),"utf8");
const first=source.indexOf("export function requireTypedOperationAckSettlementV1"),last=source.indexOf("function commitReceipt(",first);assert(first>=0&&last>first);
const object=(value:any,_path:string,keys:string[])=>{if(!value||typeof value!=="object"||Array.isArray(value)||Object.keys(value).length!==keys.length||keys.some(k=>!Object.hasOwn(value,k)))throw Error("fields");return value};
const natural=(v:any,_path:string,min:number,max:number)=>{if(!Number.isSafeInteger(v)||v<min||v>max)throw Error("integer");return v};
const decimalU64=(v:any)=>{if(typeof v!=="string"||!/^(0|[1-9][0-9]{0,19})$/.test(v)||BigInt(v)>0xffffffffffffffffn)throw Error("u64");return v};
const check=new Function("object","natural","decimalU64",new Bun.Transpiler({loader:"ts"}).transformSync(source.slice(first,last).replace("export function","function")+"\nreturn requireTypedOperationAckSettlementV1;"))(object,natural,decimalU64);
const expected={receiver:3,operation:7n,generation:9n,sequence:4,attempt:1},valid={kind:"typed-operation-ack-settled-v1",receiver:3,operation:"7",generation:"9",sequence:4,attempt:1,accepted:true};
check(valid,expected);
for(const value of [{...valid,accepted:false},{...valid,receiver:4},{...valid,operation:"8"},{...valid,generation:"10"},{...valid,sequence:5},{...valid,attempt:2},{...valid,extra:1},{...valid,operation:"07"},{...valid,operation:"18446744073709551616"}])assert.throws(()=>check(value,expected));
const req=createRequire(resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🟦️.mjs")),Ajv=req("ajv");
const schema=JSON.parse(readFileSync(resolve(".cache/rt1/tree/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🎯️action-handoff/🧬️schema/🔣️.json"),"utf8"));
const validate=new Ajv({strict:true}).compile({$ref:"#/definitions/typedOperationAckSettlementV1",definitions:schema.definitions});
assert.equal(validate(valid),true);assert.equal(validate({...valid,extra:1}),false);assert.equal(validate({...valid,operation:"18446744073709551616"}),false);
console.log("PASS exact ACK settlement token and independent schema");
