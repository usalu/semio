import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/🧾️commit-witness/🧪️tests/🔣️.json" with {type:"json"};
import numericBatches from "./🧫️numeric-batches.json" with {type:"json"};
import {strictCommittedPointerV1} from "../strict.mjs";
import {persistedDocumentBatch} from "../socket.mjs";
const owner={scope:{spaceId:"s",documentId:"neutral-document"},verifiedSurfaceId:"v",appChannelVersion:26,activationGeneration:"1",instanceId:0,surfaceRevision:1,actionSequence:1};
const request={kind:"browser-actor-action",...owner,clientInstanceId:"client"},reply={kind:"browser-actor-action-result",...owner,clientInstanceId:"client",outcome:"guest-applied",started:{operationId:"17",generation:"4"}};
const [fragment,terminal]=fixture.valid;const offers=fixture.valid.slice(0,2).map((p,i)=>({kind:"browser-actor-witness-offer",clientInstanceId:"client",owner,offerId:i+1,bytes:Array.from(new TextEncoder().encode(JSON.stringify(p)))}));const answers=offers.map(o=>({kind:"browser-actor-witness-answer",clientInstanceId:o.clientInstanceId,owner,offerId:o.offerId,accepted:true}));
const socket={},batch={batch_id:1,envelopes:[{document_id:"neutral-document",actor:"neutral-actor",mutation_id:"unrelated"},{document_id:"neutral-document",actor:"neutral-actor",mutation_id:"neutral-mutation"}]};const ack={batch_id:1,frontier:{document_id:"neutral-document"},stages:["Persisted",{Applied:{outcome:"Accepted"}}]};const input={request,reply,offers,answers,subscriber:{request:{...request,clientInstanceId:undefined},operationId:"17",generation:"4",sha256:terminal.sha256,count:1},sent:[{socket,frame:{Commands:batch}}],received:[{socket,frame:{Ack:ack}}],socket,scope:owner.scope,actor:"neutral-actor"};
test("strict witness selects exact committed subset and refuses foreign or replayed evidence",async()=>{expect(await strictCommittedPointerV1(input)).toEqual({sha256:terminal.sha256,count:1});expect(await strictCommittedPointerV1({...input,actor:"foreign"})).toBeNull();expect(await strictCommittedPointerV1({...input,subscriber:{...input.subscriber,generation:"5"}})).toBeNull();expect(await strictCommittedPointerV1({...input,answers:[...answers,answers[0]]})).toBeNull();expect(await strictCommittedPointerV1({...input,sent:[{socket:{},frame:{Commands:batch}}]})).toBeNull();expect(await strictCommittedPointerV1({...input,received:[{socket,frame:{Ack:{...ack,stages:["Persisted"]}}}]})).toBeNull();});

test("unrelated interleaved accepted mutations and foreign owner answers cannot satisfy target witness",async()=>{
 const unrelated={...batch,envelopes:[{...batch.envelopes[0]}]};expect(await strictCommittedPointerV1({...input,sent:[{socket,frame:{Commands:unrelated}}]})).toBeNull();
 const foreign={...batch,envelopes:[{...batch.envelopes[1],actor:"foreign"}]};expect(await strictCommittedPointerV1({...input,sent:[{socket,frame:{Commands:foreign}}]})).toBeNull();
 expect(await strictCommittedPointerV1({...input,answers:answers.map(a=>({...a,owner:{...a.owner,instanceId:1}}))})).toBeNull();
 expect(await strictCommittedPointerV1({...input,subscriber:{...input.subscriber,sha256:"0".repeat(64)}})).toBeNull();
 expect(await strictCommittedPointerV1({...input,received:[{socket,frame:{Ack:{...ack,stages:["Persisted",{Applied:{outcome:{Rejected:{}}}}]}}}]})).toBeNull();
 expect(await strictCommittedPointerV1({...input,received:[{socket,frame:{Ack:{...ack,stages:["Persisted",{Applied:{outcome:"Accepted"}},{Applied:{outcome:{Transformed:{envelope:{}}}}}]}}}]})).toBeNull();
 expect(persistedDocumentBatch(input.sent,[{socket,frame:{Ack:{...ack,stages:["Persisted",{Applied:{outcome:"Accepted"}},{Applied:{outcome:{Transformed:{envelope:{}}}}}]}}}],socket,owner.scope.documentId,"neutral-actor")).toBeNull();
});

test("schema numeric batch identities join only their own accepted and persisted socket",async()=>{
 const db=new Database(":memory:");
 try{
  const oracle=db.query("SELECT json_type(?1,'$.id')='integer' AND json_extract(?1,'$.id') BETWEEN 0 AND 9007199254740991 AND json_type(?1,'$.ack')='integer' AND json_extract(?1,'$.id')=json_extract(?1,'$.ack') AND json_extract(?1,'$.accepted')=1 AND json_extract(?1,'$.persisted')=1 AND json_extract(?1,'$.sameSocket')=1 AS matches");
  for(const row of numericBatches){
   const sent=[{socket,frame:{Commands:{...batch,batch_id:row.id}}}],stages=[...(row.persisted?["Persisted"]:[]),...(row.accepted?[{Applied:{outcome:"Accepted"}}]:[])];
   const received=[{socket:row.sameSocket?socket:{},frame:{Ack:{...ack,batch_id:row.ack,stages}}}];
   expect(Boolean((oracle.get(JSON.stringify(row)) as {matches:number}).matches),row.name).toBe(row.expected);
   expect(Boolean(await strictCommittedPointerV1({...input,sent,received})),row.name).toBe(row.expected);
   expect(Boolean(persistedDocumentBatch(sent,received,socket,owner.scope.documentId,"neutral-actor")),row.name).toBe(row.expected);
  }
 }finally{db.close()}
});
