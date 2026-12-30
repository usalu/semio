import assert from "node:assert/strict";
import Ajv from "ajv";
const root=process.cwd()+"/🧰️framework/🔨️modules/🛰️backbone/🧱️worker-wire/";
const schema=await import(root+"🧬️archive-application.json");
const {encodeBackboneWorkerRequest,decodeBackboneWorkerRequest,encodeBackboneWorkerResponse,decodeBackboneWorkerResponse}=await import(root+"🟦️.ts");
const accepts=new Ajv().compile(schema.default),clientInstanceId="aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa";
const request:any={kind:"document-archive-application-receipt",documentId:"fixture",clientInstanceId,receiptId:1,status:"applied"};
for(const row of [request,{...request,spaceId:"space",status:"unavailable"}]){assert.equal(accepts(row),true);assert.deepEqual(decodeBackboneWorkerRequest(encodeBackboneWorkerRequest(row)),row)}
for(const row of [{...request,receiptId:0},{...request,receiptId:-1},{...request,receiptId:1.5},{...request,receiptId:null},{...request,status:"other"},{...request,clientInstanceId:"wrong"},{...request,extra:1}]){assert.equal(accepts(row),false);assert.throws(()=>decodeBackboneWorkerRequest(encodeBackboneWorkerRequest(row)))}
const {encodeDocumentArchiveBytes}=await import("@semio-tech/framework/wire-contracts");
const event:any={kind:"event",documentId:"fixture",clientInstanceId,event:{kind:"documentArchiveReplaced",archive:encodeDocumentArchiveBytes({parent_pack:[1],parent_spr:[],members:[]})},archiveReceiptId:1};
assert.equal(new Ajv().compile((await import(root+"🧬️archive-application-event.json")).default)(event),true);
assert.deepEqual(decodeBackboneWorkerResponse(encodeBackboneWorkerResponse(event)),event);
for(const id of [0,-1,1.5,null]) assert.throws(()=>decodeBackboneWorkerResponse(encodeBackboneWorkerResponse({...event,archiveReceiptId:id})));
assert.throws(()=>decodeBackboneWorkerResponse(encodeBackboneWorkerResponse({...event,event:{kind:"documentArchiveAbsent"}})));
console.log("archive wire request and response validated");
