import { expect,test } from "bun:test";
import Ajv from "ajv";
import schema from "./state.schema.json";
import cases from "./cases.json";
import { CheckpointVerificationV1, type CheckpointVerificationStateV1 } from "./🟦️.ts";

const evidence={spaceId:"space",documentId:"document",checkpointId:"a".repeat(64),descriptorDigestV1:"b".repeat(64),head:4,aggregateSha256:"c".repeat(64)};
test("user verification reports only current scoped evidence and retires late results",async()=>{
 const valid=new Ajv().compile(schema);
 for(const row of cases){
  const held=Promise.withResolvers<typeof evidence>(),states:CheckpointVerificationStateV1[]=[];let signal!:AbortSignal;
  const owner=new CheckpointVerificationV1({spaceId:"space",documentId:"document"},async(_scope,s)=>{signal=s;return held.promise;},value=>states.push(value));
  const pending=owner.start();expect(states.at(-1)?.kind).toBe("checking");
  if(row.outcome==="cancel")owner.cancel();
  if(row.outcome==="retire")owner.close();
  if(row.outcome==="failure")held.reject(Error("unavailable"));else held.resolve(row.outcome==="foreign"?{...evidence,documentId:"other"}:row.outcome==="extra"?{...evidence,bearer:"secret"}:evidence);
  await pending;
  expect(states.at(-1)?.kind).toBe(row.result);
  expect(states.every(value=>valid(value))).toBe(true);
  if(row.outcome==="cancel"||row.outcome==="retire")expect(signal.aborted).toBe(true);
  if(row.outcome==="success"||row.outcome==="extra")expect(states.at(-1)).toEqual({kind:"verified",evidence});
  owner.close();
 }
});
test("a newer verification cancels the previous request and ignores its late answer",async()=>{
 const requests:{signal:AbortSignal;reply:ReturnType<typeof Promise.withResolvers<typeof evidence>>}[]=[],states:CheckpointVerificationStateV1[]=[];
 const owner=new CheckpointVerificationV1({spaceId:"space",documentId:"document"},async(_scope,signal)=>{const reply=Promise.withResolvers<typeof evidence>();requests.push({signal,reply});return reply.promise;},value=>states.push(value));
 const first=owner.start(),second=owner.start();
 expect(requests[0]!.signal.aborted).toBe(true);
 requests[1]!.reply.resolve(evidence);await second;
 requests[0]!.reply.resolve({...evidence,head:3});await first;
 expect(states.at(-1)).toEqual({kind:"verified",evidence});owner.close();
});
