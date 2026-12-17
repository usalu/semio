/** 🧪️ Exact native ACK framing and owner-bound settled result from staged ingress. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
const {decodeAppFrame,encodeAppFrame}=await import(resolve("🧰️framework/🔨️modules/🧾️app-channel/🎞️frame-codec/🟦️.ts"));
const {decodePackValue,encodePackValue}=await import(resolve("🧰️framework/🔨️modules/🎁️packs/🟦️.ts"));
const source=readFileSync(resolve(".cache/rt1/tree/🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/📤️publication/🟦️.ts"),"utf8");
const a=source.indexOf("export function decodeCommandOperationReservationV1"),b=source.indexOf("/** 🌳️ Accepts",a);assert(a>=0&&b>a);
const canonical=(x:Uint8Array,y:Uint8Array)=>{if(x.length!==y.length||x.some((v,i)=>v!==y[i]))throw Error("noncanonical")};
const receipt=new Function("decodeAppFrame","encodeAppFrame","decodePackValue","encodePackValue","canonical","BROWSER_ACTOR_ACTION_PACK_MAXIMUM_BYTES",new Bun.Transpiler({loader:"ts"}).transformSync(source.slice(a,b).replace("export function","function")+"\nreturn decodeCommandOperationReservationV1;"))(decodeAppFrame,encodeAppFrame,decodePackValue,encodePackValue,canonical,262144);
const effects=readFileSync(resolve(".cache/drdispatch/tree/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📤️turn-effects/🟦️.ts"),"utf8");
const c=effects.indexOf("export function isSuccessfulTerminalPageV1"),d=effects.indexOf("/** 📦️ Dormant custody",c),e=effects.indexOf("export class OwnedRangeIngressV1"),f=effects.indexOf('\ndeclare module "../🧩️hub/🟦️.ts"',e);assert(c>=0&&d>c&&e>d&&f>e);
const script=effects.slice(c,d).replace("export function","function")+effects.slice(e,f).replace("export class","class")+"\nreturn OwnedRangeIngressV1;";
const Owner=new Function("decodeCommandOperationReservationV1",new Bun.Transpiler({loader:"ts"}).transformSync(script))(receipt);
const root=".cache/drdispatch/tree/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/";
const ack=await import(resolve(root+"📨️range-ack/🟦️.ts"));
const raw=readFileSync(resolve(root+"📬️range-ingress/🟦️.ts"),"utf8").replace(/^import .*;\n/gm,"").replace("export class","class");
const ready=(page:any,expected:any)=>{assert.equal(page.lane,16);assert.equal(page.token.operation,expected.operation);return{kind:"ready",version:1,requestId:11,scope,candidate:"candidate",targetCount:2}};
const Ingress=new Function("decodeCommandOperationReservationV1","decodeTreeRangeReadyPageV1","OwnedRangeIngressV1","encodeRangeAck","isRangeAckOutcome","requireRangeAck","settledRangeAck",new Bun.Transpiler({loader:"ts"}).transformSync(raw+"\nreturn ObservedRangeIngressV1;"))(receipt,ready,Owner,ack.encodeRangeAck,ack.isRangeAckOutcome,ack.requireRangeAck,ack.settledRangeAck);
const scope={activation:"7",bodyKey:"drawing.play.layers",treeKey:"drawing-play-layers",documentRevision:"a".repeat(64),expansionRevision:2,selectionRevision:3};
const frame=encodeAppFrame({Invocation:{in_reply_to:4,output:encodePackValue({kind:"typed-operation-accepted-v1",operationId:"7",generation:"2"}),diagnostics:[],ui_scope:[],history_patch:[],messages:[],mutations:[],inverse_group:[]}});
const pg=(lane:number,seq:number,op=7n)=>({lane,token:{receiver:0,operation:op,generation:2n,sequence:seq,attempt:1},payload:new TextEncoder().encode(lane===16?"ready":"typed-operation-complete"),acknowledgement:{payload:{payload:[lane]}}});
function outcome(token:any,accepted=1){const prefix=new TextEncoder().encode("semio.typed-operation-ack-outcome.v1\0"),out=new Uint8Array(prefix.length+26);out.set(prefix);const v=new DataView(out.buffer,prefix.length);v.setUint32(0,token.receiver,true);v.setBigUint64(4,token.operation,true);v.setBigUint64(12,token.generation,true);v.setUint32(20,token.sequence,true);v.setUint8(24,token.attempt);v.setUint8(25,accepted);return out}
for(const early of [true,false]){
 const ingress=new Ingress(0,4,11,scope),r=pg(16,3),t=pg(10,4);
 if(early){ingress.observePage(r);ingress.observePage(t)}ingress.observeFrame(frame,4);if(!early){ingress.observePage(r);ingress.observePage(t)}
 const pages=ingress.takeAcknowledgements();assert.equal(pages.length,2);for(const p of pages)assert(ingress.acknowledgement(p).length>25);
 assert.throws(()=>ingress.proof(),/incomplete/);assert.throws(()=>ingress.observeSettlement(outcome({...r.token,operation:8n})),/mismatch/);
 assert.equal(ingress.observeSettlement(outcome(r.token)),true);assert.throws(()=>ingress.proof(),/incomplete/);
 assert.equal(ingress.observeSettlement(outcome(t.token)),true);const proof=ingress.proof();assert.equal(proof.operation,"7");assert.equal(proof.ready.settlement.accepted,true);assert.equal(proof.terminal.marker,"typed-operation-complete");assert.equal(proof.value.candidate,"candidate");
}
console.log("PASS exact reservation, page and positive native ACK settlement");
