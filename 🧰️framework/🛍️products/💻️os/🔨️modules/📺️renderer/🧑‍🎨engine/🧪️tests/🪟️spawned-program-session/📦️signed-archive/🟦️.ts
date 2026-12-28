import { describe, expect, it } from "bun:test";
import { Buffer } from "node:buffer";
import { decodeBackboneWorkerRequest, decodeBackboneWorkerResponse, encodeBackboneWorkerResponse, type BackboneWorkerRequest, type BackboneWorkerResponse } from "@semio-tech/framework/backbone";
import { readSignedDocumentArchiveV1, readSignedDocumentArchiveSnapshotV1 } from "../../../🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/📦️signed-archive/🟦️.ts";
import { settleRoleDocumentV1 } from "../../../🧱️elements/🏛️ShellHost/🛫️spawned-session/👁️switch-spawned-role/🚦️settle-document/🟦️.ts";
import fixture from "../🧫️fixtures/📦️signed-archive/🔣️.json";

class TestWorker extends EventTarget {
  readonly requests: BackboneWorkerRequest[] = [];
  postMessage(message: { readonly wire: Uint8Array }) {
    this.requests.push(decodeBackboneWorkerRequest(message.wire));
  }
  reply(reply: BackboneWorkerResponse): void {
    this.dispatchEvent(new MessageEvent("message", { data: { wire: encodeBackboneWorkerResponse(reply) } }));
  }
}

describe("signed archive and role transport", () => {
  it("reads the exact actor's archive in order", async () => {
    const worker = new TestWorker();
    const progress: number[][] = [];
    const result = readSignedDocumentArchiveV1(worker as unknown as Worker, fixture.scope, fixture.client, () => true,
      new AbortController().signal, (done, total) => progress.push([done, total ?? 0]));
    const request = worker.requests[0];
    if (request?.kind !== "document-archive-read") throw new Error("archive request missing");
    const whole = Buffer.concat([Buffer.alloc(fixture.pageBytes, fixture.pageValue), Buffer.from(fixture.tail)]);
    const first = { ...request, kind: "document-archive-page" as const, offset: 0, total: whole.length, bytes: whole.subarray(0, fixture.pageBytes) };
    worker.reply({ ...first, clientInstanceId: fixture.foreignClient });
    worker.reply(first);
    worker.reply({ ...first, offset: fixture.pageBytes, bytes: Uint8Array.from(fixture.tail) });
    expect(Buffer.from(await result)).toEqual(whole);
    expect(progress).toEqual([[fixture.pageBytes, whole.length], [whole.length, whole.length]]);
  });

  it("rejects a validly encoded page delivered before its predecessor", async () => {
    const worker = new TestWorker();
    const result = readSignedDocumentArchiveV1(worker as unknown as Worker, fixture.scope, fixture.client, () => true,
      new AbortController().signal, () => {});
    const request = worker.requests[0];
    if (request?.kind !== "document-archive-read") throw new Error("archive request missing");
    worker.reply({ ...request, kind: "document-archive-page", offset: fixture.pageBytes, total: fixture.pageBytes + fixture.tail.length, bytes: Uint8Array.from(fixture.tail) });
    await expect(result).rejects.toThrow("document-archive.invalid-page");
    expect(worker.requests.at(-1)).toEqual({ ...request, kind: "document-archive-read-cancel" });
  });

  it("does not accept role settlement under another scope or client", async () => {
    const worker = new TestWorker();
    const result = settleRoleDocumentV1(worker as unknown as Worker, fixture.scope, fixture.client, () => true);
    const request = worker.requests[0];
    if (request?.kind !== "document-settle") throw new Error("settle request missing");
    worker.reply({ ...request, kind: "document-settled", scope: { ...request.scope, spaceId: fixture.foreignSpace }, settled: false });
    worker.reply({ ...request, kind: "document-settled", clientInstanceId: fixture.foreignClient, settled: false });
    worker.reply({ ...request, kind: "document-settled", settled: true });
    expect(await result).toBe(true);
  });

  it("cancels the exact in-flight archive transfer", async () => {
    const worker = new TestWorker();
    const abort = new AbortController();
    const result = readSignedDocumentArchiveV1(worker as unknown as Worker, fixture.scope, fixture.client, () => true, abort.signal, () => {});
    abort.abort(new Error("cancelled by user"));
    await expect(result).rejects.toThrow("cancelled by user");
    expect(worker.requests[1]).toEqual({ ...worker.requests[0], kind: "document-archive-read-cancel" });
  });
});


describe("revision-bound archive transfer", () => {
 it("returns the checked revision only when all exact-owner pages agree", async () => {
  const worker = new TestWorker(); const result=readSignedDocumentArchiveSnapshotV1(worker as unknown as Worker, fixture.scope, fixture.client, () => true, new AbortController().signal, () => {});
  const original=worker.requests[0]; if(original?.kind!=="document-archive-read" || original.snapshot!==true) throw Error("snapshot request missing"); const {snapshot,...request}=original;
  worker.reply({...request,kind:"document-archive-page",revision:"18446744073709551615",offset:0,total:fixture.pageBytes+fixture.tail.length,bytes:Buffer.alloc(fixture.pageBytes,fixture.pageValue)} as any);
  worker.reply({...request,kind:"document-archive-page",revision:"18446744073709551615",offset:fixture.pageBytes,total:fixture.pageBytes+fixture.tail.length,bytes:Uint8Array.from(fixture.tail)} as any);
  const archive=await result; expect(archive.revision).toBe(18446744073709551615n);expect(Buffer.from(archive.bytes)).toEqual(Buffer.concat([Buffer.alloc(fixture.pageBytes,fixture.pageValue),Buffer.from(fixture.tail)]));
 });
 it("refuses pages with different revisions",async()=>{
  const worker=new TestWorker();const result=readSignedDocumentArchiveSnapshotV1(worker as unknown as Worker,fixture.scope,fixture.client,()=>true,new AbortController().signal,()=>{});const {snapshot,...request}=worker.requests[0] as any;
  worker.reply({...request,kind:"document-archive-page",revision:"1",offset:0,total:fixture.pageBytes+fixture.tail.length,bytes:Buffer.alloc(fixture.pageBytes)});
  worker.reply({...request,kind:"document-archive-page",revision:"2",offset:fixture.pageBytes,total:fixture.pageBytes+fixture.tail.length,bytes:Uint8Array.from(fixture.tail)});
  await expect(result).rejects.toThrow("document-archive.invalid-page");
 });
});


describe("revision transport validation",()=>{
 it("rejects an absent revision and sends the exact cancellation",async()=>{
  const worker=new TestWorker(), controller=new AbortController();const result=readSignedDocumentArchiveSnapshotV1(worker as unknown as Worker,fixture.scope,fixture.client,()=>true,controller.signal,()=>{});const {snapshot,...request}=worker.requests[0] as any;
  worker.reply({...request,kind:"document-archive-page",offset:0,total:fixture.tail.length,bytes:Uint8Array.from(fixture.tail)});await expect(result).rejects.toThrow("document-archive.invalid-page");expect(worker.requests.at(-1)).toEqual({...request,kind:"document-archive-read-cancel"});
 });
 it("cancels the exact opt-in transfer",async()=>{
  const worker=new TestWorker(),controller=new AbortController();const result=readSignedDocumentArchiveSnapshotV1(worker as unknown as Worker,fixture.scope,fixture.client,()=>true,controller.signal,()=>{});const {snapshot,...request}=worker.requests[0] as any;controller.abort(new Error("cancel snapshot"));await expect(result).rejects.toThrow("cancel snapshot");expect(worker.requests.at(-1)).toEqual({...request,kind:"document-archive-read-cancel"});
 });
 it("refuses out-of-range or noncanonical revisions at the wire boundary",()=>{
  const owner={requestId:crypto.randomUUID().replaceAll("-", ""),clientInstanceId:fixture.client,scope:fixture.scope};
  for(const revision of ["01","18446744073709551616","-1"]) expect(()=>decodeBackboneWorkerResponse(encodeBackboneWorkerResponse({...owner,kind:"document-archive-page",offset:0,total:fixture.tail.length,bytes:Uint8Array.from(fixture.tail),revision}))).toThrow("backbone worker: invalid archive revision");
 });
});


describe("malformed archive replies",()=>{
 it("rejects an attributable malformed page promptly and cancels exactly once",async()=>{
  const worker=new TestWorker(), controller=new AbortController();const result=readSignedDocumentArchiveSnapshotV1(worker as unknown as Worker,fixture.scope,fixture.client,()=>true,controller.signal,()=>{});const {snapshot,...request}=worker.requests[0] as any;
  worker.reply({...request,kind:"document-archive-page",offset:0,total:fixture.tail.length,bytes:Uint8Array.from(fixture.tail),revision:fixture.malformedRevision});
  const observed=await Promise.race([result.then(()=>"resolved",(e:Error)=>e.message),new Promise<string>(resolve=>setTimeout(()=>resolve("hung"),100))]);controller.abort();expect(observed).toBe("document-archive.invalid-page");expect(worker.requests.filter(x=>x.kind==="document-archive-read-cancel")).toHaveLength(1);
 });
 it("ignores malformed foreign and opaque wire messages and completes the owned read",async()=>{
  const worker=new TestWorker();const result=readSignedDocumentArchiveSnapshotV1(worker as unknown as Worker,fixture.scope,fixture.client,()=>true,new AbortController().signal,()=>{});const {snapshot,...request}=worker.requests[0] as any;
  worker.reply({...request,clientInstanceId:fixture.foreignClient,kind:"document-archive-page",offset:0,total:fixture.tail.length,bytes:Uint8Array.from(fixture.tail),revision:fixture.malformedRevision});
  worker.reply({...request,scope:{...request.scope,spaceId:fixture.foreignSpace},kind:"document-archive-page",offset:0,total:fixture.tail.length,bytes:Uint8Array.from(fixture.tail),revision:fixture.malformedRevision});
  worker.dispatchEvent(new MessageEvent("message",{data:{wire:Uint8Array.from(fixture.opaqueWire)}}));
  worker.reply({...request,kind:"document-archive-page",offset:0,total:fixture.tail.length,bytes:Uint8Array.from(fixture.tail),revision:"3"});expect((await result).revision).toBe(3n);expect(worker.requests.filter(x=>x.kind==="document-archive-read-cancel")).toHaveLength(0);
 });
});
