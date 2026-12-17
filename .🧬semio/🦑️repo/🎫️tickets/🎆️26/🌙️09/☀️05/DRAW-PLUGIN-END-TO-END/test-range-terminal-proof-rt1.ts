/** 🧪 Verifies native successful terminal marker against the actual typed-page decoder. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
const { typedOperationResult, TYPED_OPERATION_PAGE_MAGIC } = await import(resolve("🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts"));
const source = readFileSync(resolve(".cache/rt1/tree/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📤️turn-effects/🟦️.ts"), "utf8");
const start=source.indexOf("export function isSuccessfulTerminalPageV1"),end=source.indexOf("/** 📦️ Dormant custody",start);
assert(start>=0&&end>start);
const classify=new Function(new Bun.Transpiler({loader:"ts"}).transformSync(source.slice(start,end).replace("export function","function")+"\nreturn isSuccessfulTerminalPageV1;"))();
function frame(text: string,lane=10) {
 const payload=new TextEncoder().encode(text),bytes=new Uint8Array(TYPED_OPERATION_PAGE_MAGIC.length+30+payload.length);
 bytes.set(TYPED_OPERATION_PAGE_MAGIC);const h=new DataView(bytes.buffer,TYPED_OPERATION_PAGE_MAGIC.length,30);
 h.setUint32(0,7,true);h.setBigUint64(4,91n,true);h.setBigUint64(12,6n,true);h.setUint32(20,4,true);h.setUint8(24,1);h.setUint8(25,lane);h.setUint32(26,payload.length,true);bytes.set(payload,TYPED_OPERATION_PAGE_MAGIC.length+30);
 return typedOperationResult({tag:"send-message",val:{target:{tag:"shell",val:7},payload:bytes}})!;
}
const page=frame("typed-operation-complete");
assert.deepEqual(page.token,{receiver:7,operation:91n,generation:6n,sequence:4,attempt:1});assert.equal(classify(page),true);
for(const value of ["","typed-operation-complete ","typed-operation-cancelled",'{"code":"cancelled"}',"typed-operation-complet"]) assert.equal(classify(frame(value)),false);
assert.equal(classify(frame("typed-operation-complete",11)),false);
console.log("PASS successful terminal classification via actual framed decoder");
