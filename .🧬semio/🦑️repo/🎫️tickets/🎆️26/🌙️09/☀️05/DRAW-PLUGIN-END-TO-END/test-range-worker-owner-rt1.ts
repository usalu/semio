/** 🧪 Drives staged owned receipt and two-page custody with exact real command-frame decoding. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
const {decodeAppFrame,encodeAppFrame}=await import(resolve("🧰️framework/🔨️modules/🧾️app-channel/🎞️frame-codec/🟦️.ts"));
const {decodePackValue,encodePackValue}=await import(resolve("🧰️framework/🔨️modules/🎁️packs/🟦️.ts"));
const pub=readFileSync(resolve(".cache/rt1/tree/🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/📤️publication/🟦️.ts"),"utf8");
const a=pub.indexOf("export function decodeCommandOperationReservationV1"),b=pub.indexOf("/** 🌳️ Accepts",a);assert(a>=0&&b>a);
const canonical=(x:Uint8Array,y:Uint8Array)=>{if(x.length!==y.length||x.some((v,i)=>v!==y[i]))throw Error("noncanonical")};
const receipt=new Function("decodeAppFrame","encodeAppFrame","decodePackValue","encodePackValue","canonical","BROWSER_ACTOR_ACTION_PACK_MAXIMUM_BYTES",new Bun.Transpiler({loader:"ts"}).transformSync(pub.slice(a,b).replace("export function","function")+"\nreturn decodeCommandOperationReservationV1;"))(decodeAppFrame,encodeAppFrame,decodePackValue,encodePackValue,canonical,262144);
const worker=readFileSync(resolve(".cache/rt1/tree/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📤️turn-effects/🟦️.ts"),"utf8");
const c=worker.indexOf("export function isSuccessfulTerminalPageV1"),d=worker.indexOf("/** 📦️ Dormant custody",c),e=worker.indexOf("export class OwnedRangeIngressV1"),f=worker.indexOf('\ndeclare module "../🧩️hub/🟦️.ts"',e);assert(c>=0&&d>c&&e>d&&f>e);
const script=worker.slice(c,d).replace("export function","function")+worker.slice(e,f).replace("export class","class")+"\nreturn OwnedRangeIngressV1;";
const Owner=new Function("decodeCommandOperationReservationV1",new Bun.Transpiler({loader:"ts"}).transformSync(script))(receipt);
const frame=encodeAppFrame({Invocation:{in_reply_to:4,output:encodePackValue({kind:"typed-operation-accepted-v1",operationId:"7",generation:"2"}),diagnostics:[],ui_scope:[],history_patch:[],messages:[],mutations:[],inverse_group:[]}});
const page=(lane:number,op=7n)=>({lane,token:{receiver:0,operation:op,generation:2n,sequence:lane,attempt:1},payload:new TextEncoder().encode(lane===16?"ready":"typed-operation-complete"),acknowledgement:{payload:{payload:[lane]}}});
for(const early of [true,false]){
 const owner=new Owner(0,(p:any,r:any)=>{assert.equal(p.lane,16);assert.equal(r.operation,7n);return "validated"});
 if(early){owner.observePage(page(10));owner.observePage(page(16));assert.deepEqual(owner.takeAcknowledgements(),[])}
 owner.observeFrame(frame,4);
 if(!early){owner.observePage(page(16));owner.observePage(page(10))}
 const ack=owner.takeAcknowledgements();assert.deepEqual(ack.map((p:any)=>p.lane),[16,10]);assert.throws(()=>owner.takeResult(),/not available/);
 owner.confirmAcknowledgements();assert.equal(owner.takeResult(),"validated");assert.throws(()=>owner.takeResult(),/not available/);
}
const foreign=new Owner(0,()=>"ok");foreign.observePage(page(16,8n));foreign.observeFrame(frame,4);assert.deepEqual(foreign.takeAcknowledgements().map((p:any)=>p.token.operation),[8n]);assert.throws(()=>foreign.confirmAcknowledgements(),/incomplete/);
const bad=new Owner(0,()=>{throw Error("bad ready")});bad.observeFrame(frame,4);bad.observePage(page(16));assert.throws(()=>bad.takeAcknowledgements(),/bad ready/);
console.log("PASS staged command receipt + owned page custody, both orderings and one-use result");
