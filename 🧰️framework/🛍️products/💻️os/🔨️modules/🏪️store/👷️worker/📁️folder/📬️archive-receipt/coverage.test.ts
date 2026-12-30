import {expect,test} from "bun:test";
import {newArtifactState} from "../../♻️artifact-lifecycle/🟦️.ts";
import {artifacts,setWorkerPostTestSink} from "../../🧾️document-state/🟦️.ts";
import {publishTrackedArchiveV1,receiveArchiveApplicationV1} from "./🟦️.ts";

const client="aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa";
const setup=(follower=true)=>{
 const events:any[]=[],key="coverage-document",channel={postMessage:()=>{}} as unknown as BroadcastChannel;
 const state=newArtifactState({documentId:key,actor:"actor",schema:"fixture",bindings:[{kind:"folder",dataClass:"persistedLocalOnly",path:"/fixture"}]} as never,key,channel,client);
 state.followedPeer=follower;state.pendingMutations.push({id:"first"} as never,{id:"second"} as never);artifacts.set(key,state);setWorkerPostTestSink(value=>events.push(value));
 const publish=()=>{publishTrackedArchiveV1(state,new Uint8Array([1]));return events.findLast(value=>value.event?.kind==="documentArchiveReplaced").archiveReceiptId as number};
 const close=()=>{state.docAbort.abort();artifacts.delete(key);setWorkerPostTestSink(null)};return{state,events,publish,close};
};

test("applied exact receipt settles only captured follower envelope references",()=>{
 const t=setup();try{const id=t.publish(),originalSecond=t.state.pendingMutations[1]!;t.state.pendingMutations.push({id:"late"} as never);
  const replaced={id:"second"} as never;t.state.pendingMutations[1]=replaced;
  expect(receiveArchiveApplicationV1(t.state,{clientInstanceId:"bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb",receiptId:id,status:"applied",coveredLocalEditIds:["first"]})).toBe(false);
  expect(receiveArchiveApplicationV1(t.state,{clientInstanceId:client,receiptId:id+100,status:"applied",coveredLocalEditIds:["first"]})).toBe(false);
  expect(t.state.pendingMutations.map(row=>row.id)).toEqual(["first","second","late"]);
  expect(receiveArchiveApplicationV1(t.state,{clientInstanceId:client,receiptId:id,status:"applied",coveredLocalEditIds:["first","second","late","unknown"]})).toBe(true);
  expect(t.state.pendingMutations).toEqual([replaced,{id:"late"}]);expect(t.state.pendingMutations).not.toContain(originalSecond);
  expect(receiveArchiveApplicationV1(t.state,{clientInstanceId:client,receiptId:id,status:"applied",coveredLocalEditIds:["late"]})).toBe(false);
 }finally{t.close()}
});

test("unavailable and non-follower receipts never settle edits",()=>{
 for(const row of [{follower:true,status:"unavailable"},{follower:false,status:"applied"}] as const){const t=setup(row.follower);try{const id=t.publish();expect(receiveArchiveApplicationV1(t.state,{clientInstanceId:client,receiptId:id,status:row.status,coveredLocalEditIds:["first"]})).toBe(true);expect(t.state.pendingMutations.map(row=>row.id)).toEqual(["first","second"])}finally{t.close()}}
});

test("receipt from a replaced owner cannot settle either state",()=>{
 const t=setup();try{const id=t.publish();artifacts.set(t.state.runtimeKey,{} as never);expect(receiveArchiveApplicationV1(t.state,{clientInstanceId:client,receiptId:id,status:"applied",coveredLocalEditIds:["first"]})).toBe(false);expect(t.state.pendingMutations.map(row=>row.id)).toEqual(["first","second"])}finally{t.close()}
});

test("exact mutation identity and malformed evidence cannot clear another edit",()=>{
 const t=setup();try{const envelope=t.state.pendingMutations[0]!;t.state.exactLocalEnvelopes.set(envelope,{envelope:{mutation_id:"exact-id"}} as never);const id=t.publish();
  for(const ids of [[],["exact-id","exact-id"],["x".repeat(513)]])expect(receiveArchiveApplicationV1(t.state,{clientInstanceId:client,receiptId:id,status:"applied",coveredLocalEditIds:ids})).toBe(false);
  expect(t.state.pendingMutations.map(row=>row.id)).toEqual(["first","second"]);
  expect(receiveArchiveApplicationV1(t.state,{clientInstanceId:client,receiptId:id,status:"applied",coveredLocalEditIds:["first","exact-id"]})).toBe(true);expect(t.state.pendingMutations.map(row=>row.id)).toEqual(["second"]);
 }finally{t.close()}
});

test("direct browser follower captures edits from its epochless binding",()=>{
 const t=setup(false);try{(t.state.config as any).bindings=[{kind:"browser",dataClass:"persistedLocalOnly",key:"document"}];const id=t.publish();
  expect(receiveArchiveApplicationV1(t.state,{clientInstanceId:client,receiptId:id,status:"applied",coveredLocalEditIds:["first"]})).toBe(true);expect(t.state.pendingMutations.map(row=>row.id)).toEqual(["second"]);
 }finally{t.close()}
});

test("direct browser writer does not capture follower edits",()=>{
 const t=setup(false);try{(t.state.config as any).bindings=[{kind:"browser",dataClass:"persistedLocalOnly",key:"document",epoch:1}];const id=t.publish();
  expect(receiveArchiveApplicationV1(t.state,{clientInstanceId:client,receiptId:id,status:"applied",coveredLocalEditIds:["first"]})).toBe(true);expect(t.state.pendingMutations.map(row=>row.id)).toEqual(["first","second"]);
 }finally{t.close()}
});

test("proof demand accompanies only a tracked follower snapshot with edits",()=>{
 for(const row of [{follower:true,pending:true,expected:true},{follower:true,pending:false,expected:undefined},{follower:false,pending:true,expected:undefined}]){const t=setup(row.follower);try{if(!row.pending)t.state.pendingMutations=[];t.publish();expect(t.events.findLast(value=>value.event?.kind==="documentArchiveReplaced").archiveNeedsEditProof).toBe(row.expected)}finally{t.close()}}
});
