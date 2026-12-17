import { expect, test } from "bun:test";
import { encodeBackboneWorkerRequest,decodeBackboneWorkerRequest,encodeBackboneWorkerResponse,decodeBackboneWorkerResponse } from "./typed-download-signed-backbone-stage-dec13";
const clientInstanceId = "2ed849c7-6e0c-44be-9acf-3b2dc555bbfa";
const owner = {scope:{spaceId:"survey",documentId:"terrain-grid"},verifiedSurfaceId:"terrain",appChannelVersion:25,activationGeneration:"12",instanceId:0,surfaceRevision:3,actionSequence:1};
const origin = {receiver:0,operation:"18446744073709551615",generation:"18446744073709551615",sequence:4294967295,attempt:255};
test("backbone carries exact typed request and reply without u64 loss",()=>{
 for (const action of ["read","retire"] as const) {
  const request = {...owner,clientInstanceId,kind:"browser-actor-action",payload:{kind:"typed-download",action,origin}};
  expect(decodeBackboneWorkerRequest(encodeBackboneWorkerRequest(request as never))).toEqual(request);
  const result = {...owner,clientInstanceId,kind:"browser-actor-action-result",outcome:"guest-applied",mutationCount:0,commit:null,hostEffects:[],historyPatches:[],typedDownload:{origin,action,result:action==="read"?{tag:"chunk",bytes:[1,2,255]}:{tag:"accepted"}}};
  expect(decodeBackboneWorkerResponse(encodeBackboneWorkerResponse(result as never))).toEqual(result);
 }
});
test("backbone rejects malformed typed authority and wrong typed result",()=>{
 const base = {...owner,clientInstanceId,kind:"browser-actor-action"};
 for(const changed of [{...origin,attempt:256},{...origin,operation:"18446744073709551616"},{...origin,generation:"01"},{...origin,sequence:4294967296}]) {
  const request = {...base,payload:{kind:"typed-download",action:"read",origin:changed}};
  expect(()=>decodeBackboneWorkerRequest(encodeBackboneWorkerRequest(request as never))).toThrow();
 }
 const response = {...owner,clientInstanceId,kind:"browser-actor-action-result",outcome:"guest-applied",mutationCount:0,commit:null,hostEffects:[],historyPatches:[],typedDownload:{origin,action:"retire",result:{tag:"chunk",bytes:[1]}}};
 expect(()=>decodeBackboneWorkerResponse(encodeBackboneWorkerResponse(response as never))).toThrow();
});
