import { expect, test } from "bun:test";
import { settleAcknowledgedPluginTurns, settlePluginTurn } from "./🟦️.ts";
import { subscribeAcknowledgedImportTerminalV1, typedOperationAcknowledgements } from "../📬️typed-result/🟦️.ts";
const idle = { uiPatches: [], effects: [], status: {tag:"idle"}, nextWake: null };
function terminal(receiver: number) {
 const magic = new TextEncoder().encode("semio.typed-operation-page.v1\0"), bytes = new Uint8Array(magic.length + 30), view = new DataView(bytes.buffer, magic.length);
 bytes.set(magic); view.setUint32(0,receiver,true); view.setBigUint64(4,64n,true); view.setBigUint64(12,1n,true); view.setUint32(20,3,true); view.setUint8(24,1); view.setUint8(25,10); view.setUint32(26,0,true);
 return {tag:"send-message",val:{target:{tag:"shell",val:String(receiver)},payload:Array.from(bytes)}};
}
test("terminal is published only after the actual ACK and deferred actor debt cross", async () => {
 const receiver=12991, seen:unknown[]=[], gate=Promise.withResolvers<void>(); let crossings=0;
 const off=subscribeAcknowledgedImportTerminalV1(receiver,event=>seen.push(event));
 try {
  const activation={actorId:"import-terminal-ack",assertActive(){},turn:async()=>{crossings++; if(crossings===1){expect(seen).toHaveLength(0);await gate.promise;return {...idle,deferredEvents:1}} expect(seen).toHaveLength(0);return {...idle,deferredEvents:0}}};
  const pending=settlePluginTurn(activation.actorId,{...idle,effects:[terminal(receiver)]} as never,"Interactive",new Set(),undefined,false,activation as never);
  await Promise.resolve(); expect(seen).toHaveLength(0); gate.resolve(); await pending;
  expect(crossings).toBe(2); expect(seen).toEqual([{token:{receiver,operation:64n,generation:1n,sequence:3,attempt:1},lane:"terminal"}]);
 } finally {off()}
});
test("precollected terminal requires its exact ACK and successful turn", async () => {
 const receiver=12992, seen:unknown[]=[], off=subscribeAcknowledgedImportTerminalV1(receiver,event=>seen.push(event));
 try {
  const row={...idle,effects:[terminal(receiver)]}, ack=typedOperationAcknowledgements(row as never);
  const activation={actorId:"import-precollected-ack",assertActive(){},turn:async()=>idle};
  await settleAcknowledgedPluginTurns(activation.actorId,[row as never],[],undefined,activation as never); expect(seen).toHaveLength(0);
  await settleAcknowledgedPluginTurns(activation.actorId,[row as never],ack,undefined,activation as never); expect(seen).toHaveLength(1);
  const failed={actorId:"import-precollected-fail",assertActive(){},turn:async()=>{throw new Error("crossing-refused")}};
  await expect(settleAcknowledgedPluginTurns(failed.actorId,[row as never],ack,undefined,failed as never)).rejects.toThrow("crossing-refused"); expect(seen).toHaveLength(1);
 } finally {off()}
});

test("unrelated bigint patch receipts cannot break terminal acknowledgement", async () => {
 const receiver=12993, seen:unknown[]=[], off=subscribeAcknowledgedImportTerminalV1(receiver,event=>seen.push(event));
 try {
  const activation={actorId:"import-bigint-receipt",assertActive(){},turn:async()=>idle}; let accepted=false;
  await settlePluginTurn(activation.actorId,{...idle,effects:[terminal(receiver)]} as never,"Interactive",new Set(),async()=>{if(accepted)return [];accepted=true;return [{kind:"patch-ack",payload:{revision:1n}}]},false,activation as never);
  expect(seen).toHaveLength(1);
 } finally {off()}
});

test("terminal stays observable when the host hands effects off during settlement", async () => {
 const receiver=12994, seen:unknown[]=[], off=subscribeAcknowledgedImportTerminalV1(receiver,event=>seen.push(event));
 try {
  const activation={actorId:"import-effect-handoff",assertActive(){},turn:async()=>idle};
  await settlePluginTurn(activation.actorId,{...idle,effects:[terminal(receiver)]} as never,"Interactive",new Set(),undefined,false,activation as never,undefined,undefined,undefined,undefined,()=>[]);
  expect(seen).toHaveLength(1);
 } finally {off()}
});
