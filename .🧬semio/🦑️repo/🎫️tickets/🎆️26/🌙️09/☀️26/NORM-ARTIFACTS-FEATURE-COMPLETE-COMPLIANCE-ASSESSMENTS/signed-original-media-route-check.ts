/** 🧪️ Drives the real signed sender and mailbox with a deterministic WIT guest reply. */
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
const url = (path: string) => pathToFileURL(resolve(path)).href;
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import Ajv from "ajv";
import { decodeBackboneWorkerRequest, decodeBackboneWorkerResponse, encodeBackboneWorkerRequest, encodeBackboneWorkerResponse } from "@semio-tech/framework/backbone";
const { default: actionSchema } = await import(url("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🎯️action-handoff/🧬️schema/🔣️.json"));
const { BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION : version } = await import(url("🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/🟦️.ts"));
const { BrowserActorActionMailboxV1 : Mailbox } = await import(url("🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/📮️requests/🟦️.ts"));
const { SignedOriginalMediaOwner : Owner } = await import(url("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📥️original-media/🟦️.ts"));
const { SignedOriginalMediaTransfer : Transfer } = await import(url("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📥️original-media/crossing.ts"));
const { createSignedOriginalMediaExchange } = await import(url("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/signed-original-media-exchange.ts"));
const { sendOriginalMedia } = await import(url("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/original-media-sender.ts"));
const documentId="signed-doc";
const actorOwner={scope:{spaceId:"test",documentId},verifiedSurfaceId:"surface",appChannelVersion:version,activationGeneration:"1",instanceId:0,surfaceRevision:1};
const signed={kind:240,maximumFileBytes:1024*1024,loan:{operationId:"0000000000000001",generation:"0000000000000002",instanceId:0,documentId,baseRevision:"00".repeat(32)},source:{kind:"text-draft",publicationRevision:"0",destinationDigest:"aa".repeat(32)}};
const child={};
const state=()=>({child,bindingGeneration:1n,closed:false});
const transfer=new Transfer(new Owner(documentId,state));
transfer.register(signed,23);
const recorded=[];
let awaiting;
let begun=false, completed=false, cancels=0, polling=0, dispatchError;
const ack=(receipt,result)=>({kind:0,originalMediaAck:{tag:"some",val:{...receipt,result}}});
const identity={loan:signed.loan,owner:0n,seq:23n,kind:signed.kind};
const turn=async(cross,observe)=>{
  if (!cross) {
    ++polling;
    if (awaiting) { observe(ack(awaiting,"accepted")); awaiting=undefined; }
    else observe({kind:0,originalMediaAck:null});
    return;
  }
  if (cross.page) {
    const {cursor,bytes}=cross.page;
    assert.equal(cursor.owner,0n); assert.equal(cursor.seq,23n); assert.equal(cursor.generation,2n);
    assert.equal(cursor.instance,0); assert.equal(cursor.pageIndex,recorded.length);
    assert(begun && cursor.metadata>bytes.length && bytes.length<=4096 && bytes.length>0);
    recorded.push(Buffer.from(bytes));
    awaiting={...identity,extent:cursor.metadata,phase:"page",pageIndex:{tag:"some",val:cursor.pageIndex}};
    observe(ack(awaiting,"pending"));
    return;
  }
  const [event]=cross.events;
  assert.equal(event.tag,"original-media-control"); assert.equal(event.val.loan.instanceId,0);
  const phase=event.val.control.tag;
  if (phase==="begin") { assert(!begun); begun=true; }
  if (phase==="complete") { assert(begun); completed=true; }
  if (phase==="cancel") ++cancels;
  observe(ack({...identity,extent:event.val.extent,phase,pageIndex:{tag:"none"}},"accepted"));
};
const oracle=new Ajv({strict:true}); oracle.addSchema(actionSchema);
const validateRequest=oracle.getSchema(actionSchema.$id+"#/definitions/request");
const validateResult=oracle.getSchema(actionSchema.$id+"#/definitions/result");
const mailbox=new Mailbox(request=>{
  assert(validateRequest(request),JSON.stringify(validateRequest.errors));
  Promise.resolve().then(async()=>{
    const packet=decodeBackboneWorkerRequest(encodeBackboneWorkerRequest({...request,clientInstanceId:"123e4567-e89b-42d3-a456-426614174000"}));
    assert.equal(packet.kind,"browser-actor-action");
    const {clientInstanceId,payload,...rest}=packet;
    const result=await transfer.advance(payload,turn);
    const reply={...rest,kind:"browser-actor-action-result",outcome:"guest-applied",mutationCount:0,commit:null,hostEffects:[],historyPatches:[],originalMediaReceipt:result.receipt};
    assert(validateResult(reply),JSON.stringify(validateResult.errors));
    const {clientInstanceId:recipient,...settled}=decodeBackboneWorkerResponse(encodeBackboneWorkerResponse({...reply,clientInstanceId}));
    assert.equal(recipient,"123e4567-e89b-42d3-a456-426614174000");
    assert(mailbox.settle(settled));
  }).catch(error=>{dispatchError=error; mailbox.close(String(error));});
});
const exchange=createSignedOriginalMediaExchange(signed,{current:()=>true,active:()=>true,dispatch:payload=>mailbox.crossOriginalMedia(actorOwner,payload),publish:async()=>{}});
const samples=Array.from({length:8760},(_,i)=>({operativeTemperatureC:18+i%11,categoryMinC:21,categoryMaxC:27}));
const draft=JSON.stringify({name:"ü🙂",samples});
try {
  await sendOriginalMedia(signed.loan,{kind:"text",text:draft,name:"hourly.json",type:"application/json"},signed.maximumFileBytes,(frame,bytes)=>exchange.cross(frame,bytes,()=>true),{signal:new AbortController().signal,current:()=>true,progress:()=>{}});
} catch(error){throw dispatchError??error}
const actual=Buffer.concat(recorded);
assert(completed && cancels===0 && polling===recorded.length);
assert.equal(createHash("sha256").update(actual).digest("hex"),createHash("sha256").update(draft).digest("hex"));
assert.equal(JSON.parse(actual.toString()).samples.length,8760);
await assert.rejects(transfer.advance({kind:"original-media",issued:signed,frame:{phase:"cancel"}},turn),/stale-owner/);
transfer.register(signed,23);
const cancelled=await transfer.advance({kind:"original-media",issued:signed,frame:{phase:"cancel"}},turn);
assert.equal(cancelled.receipt.result,"accepted"); assert.equal(cancels,1);
console.log("Signed sender, mailbox, Store crossing and WIT ack reconstructed",actual.length,"bytes across",recorded.length,"pages. Issued cancellation retired.");

