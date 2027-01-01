import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import rows from "./ack.json" with {type:"json"};
import {atomicHubAckDispositionV1, acknowledgeAtomicHubGroup} from "../🟦️.ts";
import {outgoing} from "../🚿️queue/🟦️.ts";
import {newArtifactState} from "../../♻️artifact-lifecycle/🟦️.ts";
import {setWorkerPostTestSink} from "../../🧾️document-state/🟦️.ts";
import {IndexedDbDouble} from "../../🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";
import {durableOutbox,OUTBOX_DATABASE_NAME,OUTBOX_STORE} from "../../📮️hub-outbox/🗄️durable/🟦️.ts";
import {bindDurableOutbox} from "../../📮️hub-outbox/🟦️.ts";
import retry from "./release-retry.json" with {type:"json"};
import retrySchema from "./release-retry-schema.json" with {type:"json"};

test("atomic receipt retires only on durable accepted or an exact rejection",()=>{const schema={type:"array",items:{type:"object",additionalProperties:false,required:["name","stages","expected"],properties:{name:{type:"string"},stages:{type:"array"},expected:{enum:["accepted","rejected","pending"]}}}};expect(new Ajv({strict:true}).validate(schema,rows)).toBe(true);const db=new Database(":memory:");try{for(const row of rows){const applied=row.stages.filter(x=>typeof x==="object"&&x!==null&&"Applied" in x),outcome=applied.length===1?(applied[0] as any).Applied.outcome:null,rejected=typeof outcome==="object"&&outcome!==null&&"Rejected" in outcome,persisted=row.stages.includes("Persisted" as never);const oracle=(db.query("select case when ? != 1 then ? when ? then ? when ? and ? then ? else ? end as result").get(applied.length,"pending",rejected?1:0,"rejected",outcome==="Accepted"?1:0,persisted?1:0,"accepted","pending") as {result:string}).result;expect(oracle,row.name).toBe(row.expected);expect(atomicHubAckDispositionV1(row.stages as any),row.name).toBe(row.expected);}}finally{db.close();}});


test("terminal group acknowledgement retains its exact flight if release refuses", async () => {
 expect(new Ajv().validate(retrySchema,retry)).toBe(true);
 const local=new IndexedDbDouble(),writer=durableOutbox({factory:local.factory}).writer({user:"atomic",document:"document"});
 const state=newArtifactState({documentId:"document",actor:"actor",schema:"fixture",bindings:[]} as never,"document",{postMessage(){}} as never);
 const socket={} as WebSocket,events:unknown[]=[];state.socket=socket;
 const envelopes=retry.ids.map((id,index)=>({id:"local-"+index}) as never);
 const group={editId:retry.editId,rows:envelopes,parts:[]};
 const flight={id:retry.batchId,socket};
 const slot={assembly:null,queue:[group],heldBytes:0,heldMessages:0,flight,retry:null,refused:false};
 outgoing.set(state,slot);bindDurableOutbox(state,writer);setWorkerPostTestSink(value=>events.push(value));
 try {
  writer.append(retry.ids.map(id=>({id,dependencies:[],payload:{}})));await writer.settled();
  for(let i=0;i<envelopes.length;i++)state.exactLocalEnvelopes.set(envelopes[i]!,{envelope:{mutation_id:retry.ids[i]},bytes:i===0?retry.bytes:0,messages:i===0?retry.messages:0} as never);
  state.pendingMutations=[...envelopes];state.pendingDocumentBackboneBytes=0;state.pendingDocumentBackboneMessages=retry.messages;
  expect(acknowledgeAtomicHubGroup(state,retry.batchId,[{Applied:{outcome:"Accepted"}}] as never)).toBe(true);
  expect(slot.flight).toBe(flight);expect(slot.queue).toEqual([group]);
  expect(()=>acknowledgeAtomicHubGroup(state,retry.batchId,retry.stages as never)).toThrow();
  await writer.settled();
  expect(slot.flight).toBe(flight);expect(slot.queue).toEqual([group]);expect(state.pendingMutations).toEqual(envelopes);
  expect(local.rows(OUTBOX_DATABASE_NAME,OUTBOX_STORE).map(row=>row.id)).toEqual(retry.ids);
  expect(events).toEqual([]);
  state.pendingDocumentBackboneBytes=retry.bytes;
  expect(acknowledgeAtomicHubGroup(state,retry.batchId,retry.stages as never)).toBe(true);
  await writer.settled();
  expect(slot.flight).toBeNull();expect(slot.queue).toEqual([]);expect(state.pendingMutations).toEqual([]);
  expect(local.rows(OUTBOX_DATABASE_NAME,OUTBOX_STORE)).toEqual([]);
  expect(acknowledgeAtomicHubGroup(state,retry.batchId,retry.stages as never)).toBe(false);
 } finally {setWorkerPostTestSink(null);await writer.close()}
});
