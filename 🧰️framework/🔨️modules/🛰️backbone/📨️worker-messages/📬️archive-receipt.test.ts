import { encodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import Ajv2020 from "ajv/dist/2020";
import schema from "./📬️archive-receipt.schema.json";
import { test, expect } from "bun:test";
import { archiveReceiptAcceptsEditIdsV1, encodeBackboneWorkerRequest, decodeBackboneWorkerRequest, encodeBackboneWorkerResponse, decodeBackboneWorkerResponse } from "../🧱️worker-wire/🟦️.ts";

test("archive application receipt wire retains exact owner and rejects malformed status and identity", () => {
  const value = { kind: "document-archive-application-receipt", documentId: "drawing", clientInstanceId: "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa", receiptId: 7, status: "applied" } as const;
  expect(decodeBackboneWorkerRequest(encodeBackboneWorkerRequest(value as never))).toEqual(value);
  for (const bad of [{ ...value, receiptId: 0 }, { ...value, status: "done" }, { ...value, clientInstanceId: "" }, { ...value, extra: true }]) expect(() => decodeBackboneWorkerRequest(encodeBackboneWorkerRequest(bad as never))).toThrow();
});

test("independent schema validator agrees on receipt ownership", () => {
 const valid=new Ajv2020().compile(schema);const value={kind:"document-archive-application-receipt",documentId:"drawing",clientInstanceId:"aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa",receiptId:7,status:"applied"};
 expect(valid(value)).toBe(true);expect(valid({...value,receiptId:0})).toBe(false);expect(valid({...value,status:"done"})).toBe(false);expect(valid({...value,extra:true})).toBe(false);
});

test("archive event receipt carries only the exact valid scoped owner", () => {
 const event={kind:"event",documentId:"drawing",clientInstanceId:"aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa",scope:{spaceId:"space",documentId:"drawing"},event:{kind:"documentArchiveReplaced",archive:encodeDocumentArchiveBytes({parent_pack:[1],parent_spr:[],members:[]})},archiveReceiptId:7} as const;
 expect(decodeBackboneWorkerResponse(encodeBackboneWorkerResponse(event))).toEqual(event);
 for(const bad of [{...event,archiveReceiptId:0},{...event,scope:{...event.scope,documentId:"other"}},{...event,extra:true}])expect(()=>decodeBackboneWorkerResponse(encodeBackboneWorkerResponse(bad as never))).toThrow();
});

import coverage from "./📬️archive-coverage.json";

test("archive coverage is bounded, unique and schema validated",()=>{
 const oracle=new Ajv2020().compile(schema),base={kind:"document-archive-application-receipt",documentId:"drawing",clientInstanceId:"aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa",receiptId:7,status:"applied"};
 for(const row of [...coverage,{name:"too-many",ids:Array.from({length:4097},(_,i)=>String(i)),valid:false},{name:"too-long",ids:["a".repeat(513)],valid:false}]){
  const value={...base,...row.ids===null?{}:{coveredLocalEditIds:row.ids}};expect(oracle(value),row.name).toBe(row.valid);
  if (row.ids !== null) expect(archiveReceiptAcceptsEditIdsV1(row.ids), row.name).toBe(row.valid);
  if(row.valid)expect(decodeBackboneWorkerRequest(encodeBackboneWorkerRequest(value as never)),row.name).toEqual(value);else expect(()=>decodeBackboneWorkerRequest(encodeBackboneWorkerRequest(value as never)),row.name).toThrow();
 }
});

import eventSchema from "./📬️archive-event.schema.json";
test("archive proof demand is exclusive to a valid tracked replacement",()=>{
 const base={kind:"event",documentId:"drawing",clientInstanceId:"aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa",scope:{spaceId:"space",documentId:"drawing"},event:{kind:"documentArchiveReplaced",archive:encodeDocumentArchiveBytes({parent_pack:[1],parent_spr:[],members:[]})},archiveReceiptId:7};
 const valid=new Ajv2020().compile(eventSchema),yes={...base,archiveNeedsEditProof:true};expect(valid(yes)).toBe(true);expect(decodeBackboneWorkerResponse(encodeBackboneWorkerResponse(yes as never))).toEqual(yes);
 for(const bad of [{...base,archiveNeedsEditProof:false},{...base,archiveNeedsEditProof:1},{...base,archiveReceiptId:undefined,archiveNeedsEditProof:true},{...base,archiveNeedsEditProof:true,extra:true},{...base,archiveNeedsEditProof:true,scope:{spaceId:"space",documentId:"other"}},{...base,archiveNeedsEditProof:true,event:{kind:"documentArchiveAbsent"}}]){if(!("scope" in bad && bad.scope?.documentId === "other"))expect(valid(bad)).toBe(false);expect(()=>decodeBackboneWorkerResponse(encodeBackboneWorkerResponse(bad as never))).toThrow();}
});
