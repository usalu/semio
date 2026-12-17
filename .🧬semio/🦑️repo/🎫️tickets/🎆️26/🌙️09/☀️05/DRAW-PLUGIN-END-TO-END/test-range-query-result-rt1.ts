/** 🧪 Cross-checks staged tag 16 page and canonical ready payload against drtx schema. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
const actorPath=resolve(".cache/rt1/tree/🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts");
let actor=readFileSync(actorPath,"utf8");
const cold=pathToFileURL(resolve("🧰️framework/🔨️modules/🎭️actor/📥️cold-pair/🟦️.ts")).href;
actor=actor.replace('"../../📥️cold-pair/🟦️.ts"',JSON.stringify(cold));
const moduleText=new Bun.Transpiler({loader:"ts"}).transformSync(actor);
const codec=await import("data:text/javascript;base64,"+Buffer.from(moduleText).toString("base64"));
const {encodePackValue,decodePackValue,packValueToExactJson,packUInt}=await import(resolve("🧰️framework/🔨️modules/🎁️packs/🟦️.ts"));
const pub=readFileSync(resolve(".cache/rt1/tree/🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/📤️publication/🟦️.ts"),"utf8");
const begin=pub.indexOf("export function decodeTreeRangeReadyPageV1"), end=pub.indexOf("/** 📬️ Accepts only ordinary",begin);assert(begin>=0&&end>begin);
const record=(v:unknown)=>{if(v===null||typeof v!=="object"||Array.isArray(v)||Object.getPrototypeOf(v)!==Object.prototype)throw Error("object");return v as Record<string,unknown>};
const exact=(v:unknown,keys:string[])=>{const r=record(v);if(keys.some(k=>!Object.hasOwn(r,k))||Object.keys(r).some(k=>!keys.includes(k)))throw Error("fields");return r};
const canonical=(a:Uint8Array,b:Uint8Array)=>{if(a.length!==b.length||a.some((x,i)=>x!==b[i]))throw Error("noncanonical")};
const ready=new Function("decodePackValue","encodePackValue","packValueToExactJson","exact","canonical",new Bun.Transpiler({loader:"ts"}).transformSync(pub.slice(begin,end).replace("export function","function")+"\nreturn decodeTreeRangeReadyPageV1;"))(decodePackValue,encodePackValue,packValueToExactJson,exact,canonical);
const scope={activation:"act",bodyKey:"drawing.play.layers",treeKey:"drawing-play-layers",documentRevision:"a".repeat(64),expansionRevision:3,selectionRevision:4};
const value={kind:"ready",version:1,requestId:11,scope,candidate:"opaque",targetCount:9};
const expected={receiver:7,operation:91n,generation:6n,requestId:11,scope};
const pack=(v:any)=>encodePackValue({...v,version:packUInt(BigInt(v.version)),requestId:packUInt(BigInt(v.requestId)),targetCount:packUInt(BigInt(v.targetCount)),scope:{...v.scope,expansionRevision:packUInt(BigInt(v.scope.expansionRevision)),selectionRevision:packUInt(BigInt(v.scope.selectionRevision))}});
function page(v:any,lane=16,receiver=7,operation=91n,generation=6n){
 const payload=pack(v),bytes=new Uint8Array(codec.TYPED_OPERATION_PAGE_MAGIC.length+30+payload.length);
 bytes.set(codec.TYPED_OPERATION_PAGE_MAGIC);const h=new DataView(bytes.buffer,codec.TYPED_OPERATION_PAGE_MAGIC.length,30);
 h.setUint32(0,receiver,true);h.setBigUint64(4,operation,true);h.setBigUint64(12,generation,true);h.setUint32(20,1,true);h.setUint8(24,1);h.setUint8(25,lane);h.setUint32(26,payload.length,true);bytes.set(payload,codec.TYPED_OPERATION_PAGE_MAGIC.length+30);
 return codec.typedOperationResult({tag:"send-message",val:{target:{tag:"shell",val:receiver},payload:bytes}})!;
}
assert.equal(codec.TYPED_OPERATION_RESULT_LANE_MAX,16);assert.equal(codec.TYPED_OPERATION_LANE_QUERY_RESULT,16);assert.throws(()=>page(value,17));
assert.deepEqual(ready(page(value),expected),value);
for(const bad of [{...value,ids:["x"]},{...value,candidate:""},{...value,candidate:"x".repeat(257)},{...value,candidate:"x"+String.fromCharCode(0)},{...value,targetCount:0},{...value,kind:"prepare"},{...value,scope:{...scope,documentRevision:"b".repeat(64)}},{...value,scope:{...scope,extra:true}}])assert.throws(()=>ready(page(bad),expected));
for(const p of [page(value,15),page(value,16,8),page(value,16,7,92n),page(value,16,7,91n,7n)])assert.throws(()=>ready(p,expected));
assert.throws(()=>ready({...page(value),payload:new Uint8Array(4097)},expected));
assert.throws(()=>ready({...page(value),payload:new Uint8Array([...pack(value),0])},expected));
const req=createRequire(resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🟦️.mjs")),Ajv=req("ajv");
const schema=JSON.parse(readFileSync(resolve(".cache/drtx/tree/🧰️framework/🔨️modules/🖱️ui/🎬️action/🌳️tree-range/🧬️schema/🔣️.json"),"utf8"));
const validate=new Ajv({strict:true}).compile({$ref:"#/definitions/Ready",definitions:schema.definitions});
assert.equal(validate(value),true);assert.equal(validate({...value,ids:["x"]}),false);assert.equal(validate({...value,candidate:""}),false);
console.log("PASS staged tag16 actual decoder, canonical ready and independent schema");

const vectorsDir=resolve(".cache/rt1/tree/🧰️framework/🔨️modules/🎭️actor/🧪️tests/🗞️typed-operation-page/🧫️fixtures");
const vectors=JSON.parse(readFileSync(resolve(vectorsDir,"🔣️.json"),"utf8")), vectorSchema=JSON.parse(readFileSync(resolve(vectorsDir,"🧬️.json"),"utf8"));
const vectorValidator=new Ajv({strict:true}).compile(vectorSchema);
assert.equal(vectorValidator(vectors),true,JSON.stringify(vectorValidator.errors));
assert.deepEqual(vectors.invalidTags,[17,255]);assert.equal(vectors.lanes.length,17);
let accepted=0;for(const entry of vectors.lanes){const p=page(value,entry.tag);assert.equal(p.lane,entry.tag);accepted++}
for(const tag of vectors.invalidTags)assert.throws(()=>page(value,tag));
assert.equal(accepted,17);
console.log("PASS neutral lane fixture/schema and actual staged actor decoder");

const worker=readFileSync(resolve(".cache/rt1/tree/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📤️turn-effects/🟦️.ts"),"utf8");
const hstart=worker.indexOf("export class OwnedReadyTerminalV1"), hend=worker.indexOf("/** 🎫️ Bounded ingress owner",hstart);
const sstart=worker.indexOf("export function isSuccessfulTerminalPageV1"),send=worker.indexOf("/** 📦️ Dormant custody",sstart);assert(hstart>=0&&hend>hstart&&sstart>=0&&send>sstart);
const handoffSource=worker.slice(sstart,send).replace("export function","function")+worker.slice(hstart,hend).replace("export class","class")+"\nreturn OwnedReadyTerminalV1;";
const Handoff=new Function(new Bun.Transpiler({loader:"ts"}).transformSync(handoffSource))();
function terminal(){const p=page(value,10);return {...p,payload:new TextEncoder().encode("typed-operation-complete")}}
for(const order of [0,1]){
 const h=new Handoff(7,(p:any)=>ready(p,expected)),rp=page(value),tp=terminal();
 if(order===0){h.offer(rp);h.offer(tp);h.accept({operation:91n,generation:6n})}
 else{h.accept({operation:91n,generation:6n});h.offer(tp);h.offer(rp)}
 const ack=h.acknowledgeReady();assert.deepEqual(ack.value,value);assert.deepEqual(ack.token,rp.token);
 assert.throws(()=>h.acknowledgeReady(),/not ready/);assert.deepEqual(h.finish().token,tp.token);assert.throws(()=>h.finish(),/not ready/);
}
const reject=new Handoff(7,(p:any)=>ready(p,expected));reject.accept({operation:91n,generation:6n});reject.offer(page(value,16,7,92n));
assert.throws(()=>reject.acknowledgeReady(),/not ready/);reject.retire();assert.throws(()=>reject.finish(),/not ready/);
const invalid=new Handoff(7,(p:any)=>ready(p,expected));invalid.offer(page({...value,ids:["x"]}));invalid.accept({operation:91n,generation:6n});
assert.throws(()=>invalid.acknowledgeReady());assert.throws(()=>invalid.finish(),/not ready/);
console.log("PASS staged ready and terminal ordering with scoped validation and exact ACK tokens");
