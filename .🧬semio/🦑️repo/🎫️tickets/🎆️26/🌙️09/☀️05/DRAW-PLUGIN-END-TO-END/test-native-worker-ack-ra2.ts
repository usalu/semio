/** 🧪 Cross-checks staged worker binary ACK against the staged native wire declaration. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
const native=readFileSync(resolve(".cache/ra1/tree/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/📨️event-dispatch/🧾️ack-outcome/🦀️.rs"),"utf8");
const worker=readFileSync(resolve(".cache/ra2/tree/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📤️turn-effects/🟦️.ts"),"utf8");
const start=worker.indexOf("const OBSERVED_ACK_REQUEST_V1"),end=worker.indexOf('\ndeclare module "../🧩️hub/🟦️.ts"',start);assert(start>=0&&end>start);
const section=worker.slice(start,end).replaceAll("export function","function")+"\nreturn {observedAckRequestV1,requireObservedAckOutcomeV1};";
const {observedAckRequestV1,requireObservedAckOutcomeV1}=new Function(new Bun.Transpiler({loader:"ts"}).transformSync(section))();
const reqMagic="semio.typed-operation-ack-observe.v1\0",outMagic="semio.typed-operation-ack-outcome.v1\0";
assert(native.includes('b"semio.typed-operation-ack-observe.v1\\0"'));assert(native.includes('b"semio.typed-operation-ack-outcome.v1\\0"'));
const token={receiver:7,operation:0xffffffffffffffffn,generation:9n,sequence:3,attempt:2},req=observedAckRequestV1({token});
assert.equal(Buffer.from(req).subarray(0,Buffer.byteLength(reqMagic)).toString(),reqMagic);
const body=Buffer.from(req).subarray(Buffer.byteLength(reqMagic)),out=Buffer.concat([Buffer.from(outMagic),body,Buffer.from([1])]);
requireObservedAckOutcomeV1(out,7,token);
for(const expected of [{...token,receiver:8},{...token,operation:4n},{...token,generation:10n},{...token,sequence:4},{...token,attempt:3}])assert.throws(()=>requireObservedAckOutcomeV1(out,7,expected));
assert.throws(()=>requireObservedAckOutcomeV1(out,8,token));assert.throws(()=>requireObservedAckOutcomeV1(Buffer.concat([out,Buffer.from([0])]),7,token));
for(const outcome of [0,2]){const bad=Buffer.from(out);bad[bad.length-1]=outcome;assert.throws(()=>requireObservedAckOutcomeV1(bad,7,token))}
const wrong=Buffer.from(out);wrong[0]^=1;assert.throws(()=>requireObservedAckOutcomeV1(wrong,7,token));
console.log("PASS staged native/worker opt-in ACK wire and strict token/positive outcome");

const begin=worker.indexOf("export class ReservationTurnEffects");assert(begin>=0);
const routeCode=worker.slice(begin).replace("export class","class")+"\nreturn ReservationTurnEffects;";
const args=["browserActorTurnResult","browserActorRecord","browserActorBytes","typedOperationResult","typedOperationPageAnswerV1","parseBrowserActorHostEffectBytesV1","BROWSER_ACTOR_ACTION_MUTATION_MAXIMUM","HISTORY_TRANSITION_DIFF_SCHEMA"];
const Route=new Function(...args,new Bun.Transpiler({loader:"ts"}).transformSync(routeCode))((v:any)=>v,(v:any)=>v,(v:any)=>Uint8Array.from(v),()=>null,()=>{throw Error("unexpected page")},(v:any)=>v,4096,"history");
const instance=new Route({session:{localEffectTail:Promise.resolve(),localEffectFailure:null}});
const scoped={...token,receiver:0},scopedReq=Buffer.from(observedAckRequestV1({token:scoped}));
const scopedOut=Buffer.concat([Buffer.from(outMagic),scopedReq.subarray(Buffer.byteLength(reqMagic)),Buffer.from([1])]);
let called=0;const routed=await instance.routeTurnEffects({effects:[{tag:"send-message",val:{target:{tag:"shell",val:0},payload:scopedOut}}]},"ordinary",(payload:Uint8Array)=>{called++;requireObservedAckOutcomeV1(payload,0,scoped);return true});
assert.equal(called,1);assert.equal(routed.acknowledgements.length,0);assert.equal(routed.receipts.length,0);
console.log("PASS actual worker receiveReply ingress intercepts exact opt-in outcome");
