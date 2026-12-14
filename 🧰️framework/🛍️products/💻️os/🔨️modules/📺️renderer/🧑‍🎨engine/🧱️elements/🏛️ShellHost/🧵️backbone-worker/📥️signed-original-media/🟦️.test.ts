import { expect, test } from "bun:test";
import { decodeBackboneWorkerRequest, encodeBackboneWorkerResponse } from "@semio-tech/framework/backbone";
import { signedOriginalMediaExchange } from "./🟦️.ts";

const loan = { operationId: "0000000000000001", generation: "0000000000000002", instanceId: 0, documentId: "d", baseRevision: "a".repeat(64) };
const request = { loan, kind: 1, maximumFileBytes: 8192 };
function fixture(publish: (result: any) => Promise<"applied" | "unavailable">, cancelEffects = false) {
  const listeners = new Set<(event: any) => void>(), sent: string[] = [];
  const worker = { addEventListener: (kind: string, fn: any) => { if (kind === "message") listeners.add(fn); }, removeEventListener: (kind: string, fn: any) => { if (kind === "message") listeners.delete(fn); }, postMessage: (message: any) => {
    const input = decodeBackboneWorkerRequest(message.wire) as any; sent.push(input.kind + (input.frame ? ":" + input.frame.kind : ""));
    const status = input.kind === "signed-original-media-open" ? "opened" : input.kind === "signed-original-media-cancel" ? "cancel-pending" : "accepted";
    const reply = { kind: "signed-original-media-reply", spaceId: "s", documentId: "d", clientInstanceId: "c", requestId: input.requestId, status, mutationCount: 0, hostEffects: cancelEffects && input.frame?.kind === "cancel" ? [[1]] : [], historyPatches: [] };
    queueMicrotask(() => { for (const receive of listeners) receive({ data: { wire: encodeBackboneWorkerResponse(reply as any) } }); });
  } };
  return { sent, exchange: signedOriginalMediaExchange(worker as any, { spaceId: "s", documentId: "d", clientInstanceId: "c" }, request, () => true, publish) };
}
const begin = { kind: "begin" as const, loan, name: "a.png", mediaType: "image/png", byteLength: 1 };

test("ambiguous application fences a repeated step before worker or effects while permitting empty cancellation", async () => {
  let calls = 0;
  const { exchange, sent } = fixture(async () => { calls++; throw Error("partial history"); });
  await expect(exchange.cross(begin, undefined, () => true)).rejects.toThrow("partial history");
  const before = [...sent];
  await expect(exchange.cross(begin, undefined, () => true)).rejects.toThrow("signed-original-media.application-ambiguous");
  expect(sent).toEqual(before); expect(calls).toBe(1);
  await exchange.cross({ kind: "cancel", loan }, undefined, () => true);
  expect(sent.slice(-2)).toEqual(["signed-original-media-cancel", "signed-original-media-cross:cancel"]);
  expect(calls).toBe(1);
});

test("unavailable publication is not accepted as applied", async () => {
  const { exchange, sent } = fixture(async () => "unavailable");
  await expect(exchange.cross(begin, undefined, () => true)).rejects.toThrow("signed-original-media.application-ambiguous");
  const count = sent.length;
  await expect(exchange.cross(begin, undefined, () => true)).rejects.toThrow("signed-original-media.application-ambiguous");
  expect(sent.length).toBe(count);
});

test("explicitly applied publication permits the next step", async () => {
  let calls = 0;
  const { exchange, sent } = fixture(async () => { calls++; return "applied"; });
  await exchange.cross(begin, undefined, () => true);
  await exchange.cross({ kind: "page", loan, index: 0, byteLength: 1 }, new Uint8Array([7]), () => true);
  expect(sent).toEqual(["signed-original-media-open", "signed-original-media-cross:begin", "signed-original-media-cross:page"]);
  expect(calls).toBe(2);
});

test("cancellation with new effects remains ambiguous and never applies them", async () => {
  let calls = 0;
  const { exchange, sent } = fixture(async () => { calls++; throw Error("partial history"); }, true);
  await expect(exchange.cross(begin, undefined, () => true)).rejects.toThrow("partial history");
  await expect(exchange.cross({ kind: "cancel", loan }, undefined, () => true)).rejects.toThrow("signed-original-media.application-ambiguous");
  expect(sent.slice(-2)).toEqual(["signed-original-media-cancel", "signed-original-media-cross:cancel"]);
  expect(calls).toBe(1);
});

test("an ambiguous terminal cannot be mistaken for successful cancellation", async () => {
  let calls = 0;
  const { exchange, sent } = fixture(async () => { if (++calls === 3) throw Error("terminal partial"); return "applied"; });
  await exchange.cross(begin, undefined, () => true);
  await exchange.cross({ kind: "page", loan, index: 0, byteLength: 1 }, new Uint8Array([7]), () => true);
  await expect(exchange.cross({ kind: "complete", loan }, undefined, () => true)).rejects.toThrow("terminal partial");
  const before = [...sent];
  await expect(exchange.cross({ kind: "cancel", loan }, undefined, () => true)).rejects.toThrow("signed-original-media.application-ambiguous");
  expect(sent).toEqual(before); expect(calls).toBe(3);
});

test("a fully applied terminal acknowledges the same exact worker request", async () => {
  const listeners = new Set<(event: any) => void>(), seen: any[] = []; let published = 0;
  const worker = { addEventListener: (kind: string, fn: any) => { if (kind === "message") listeners.add(fn); }, removeEventListener: (kind: string, fn: any) => { if (kind === "message") listeners.delete(fn); }, postMessage: (message: any) => {
    const input = decodeBackboneWorkerRequest(message.wire) as any; seen.push(input);
    const status = input.kind === "signed-original-media-open" ? "opened" : "accepted";
    const reply = { kind: "signed-original-media-reply", spaceId: "s", documentId: "d", clientInstanceId: "c", requestId: input.requestId, status, mutationCount: input.frame?.kind === "complete" ? 1 : 0, hostEffects: [], historyPatches: [] };
    queueMicrotask(() => { for (const receive of listeners) receive({ data: { wire: encodeBackboneWorkerResponse(reply as any) } }); });
  } };
  const exchange = signedOriginalMediaExchange(worker as any, { spaceId: "s", documentId: "d", clientInstanceId: "c" }, request, () => true, async () => { published++; return "applied"; });
  await exchange.cross(begin, undefined, () => true);
  await exchange.cross({ kind: "page", loan, index: 0, byteLength: 1 }, new Uint8Array([7]), () => true);
  await exchange.cross({ kind: "complete", loan }, undefined, () => true);
  const terminal = seen.find(row => row.frame?.kind === "complete"), applied = seen.find(row => row.kind === "signed-original-media-applied");
  expect(applied?.requestId).toBe(terminal.requestId); expect(applied?.issued).toEqual(terminal.issued); expect(published).toBe(3);
});

test("lost applied acknowledgement can retry without reapplying terminal effects", async () => {
  const listeners = new Set<(event: any) => void>(), seen: any[] = []; let published = 0, drop = true;
  const worker = { addEventListener: (kind: string, fn: any) => { if (kind === "message") listeners.add(fn); }, removeEventListener: (kind: string, fn: any) => { if (kind === "message") listeners.delete(fn); }, postMessage: (message: any) => {
    const input = decodeBackboneWorkerRequest(message.wire) as any; seen.push(input);
    if (input.kind === "signed-original-media-applied" && drop) { drop = false; throw Error("disconnected"); }
    const reply = { kind: "signed-original-media-reply", spaceId: "s", documentId: "d", clientInstanceId: "c", requestId: input.requestId, status: input.kind === "signed-original-media-open" ? "opened" : "accepted", mutationCount: input.frame?.kind === "complete" ? 1 : 0, hostEffects: [], historyPatches: [] };
    queueMicrotask(() => { for (const receive of listeners) receive({ data: { wire: encodeBackboneWorkerResponse(reply as any) } }); });
  } };
  const exchange = signedOriginalMediaExchange(worker as any, { spaceId: "s", documentId: "d", clientInstanceId: "c" }, request, () => true, async () => { published++; return "applied"; });
  await exchange.cross(begin, undefined, () => true);
  await exchange.cross({ kind: "page", loan, index: 0, byteLength: 1 }, new Uint8Array([7]), () => true);
  await exchange.cross({ kind: "complete", loan }, undefined, () => true);
  await expect(exchange.cross({ kind: "complete", loan: { ...loan, generation: "0000000000000003" } }, undefined, () => true)).rejects.toThrow("changed-loan");
  expect(published).toBe(3); expect(seen.filter(row => row.frame?.kind === "complete")).toHaveLength(1);
  const acknowledgements = seen.filter(row => row.kind === "signed-original-media-applied"); expect(acknowledgements).toHaveLength(2); expect(acknowledgements[0].requestId).toBe(acknowledgements[1].requestId);
});

test("cancellation interrupts a lost terminal reply without issuing another crossing", async () => {
  const listeners = new Set<(event: any) => void>(), seen: any[] = []; let published = 0;
  const worker = { addEventListener: (kind: string, fn: any) => { if (kind === "message") listeners.add(fn); }, removeEventListener: (kind: string, fn: any) => { if (kind === "message") listeners.delete(fn); }, postMessage: (message: any) => {
    const input = decodeBackboneWorkerRequest(message.wire) as any; seen.push(input);
    if (input.frame?.kind === "complete") return;
    const reply = { kind: "signed-original-media-reply", spaceId: "s", documentId: "d", clientInstanceId: "c", requestId: input.requestId, status: input.kind === "signed-original-media-open" ? "opened" : "accepted", mutationCount: 0, hostEffects: [], historyPatches: [] };
    queueMicrotask(() => { for (const receive of listeners) receive({ data: { wire: encodeBackboneWorkerResponse(reply as any) } }); });
  } };
  const exchange = signedOriginalMediaExchange(worker as any, { spaceId: "s", documentId: "d", clientInstanceId: "c" }, request, () => true, async () => { published++; return "applied"; });
  await exchange.cross(begin, undefined, () => true);
  await exchange.cross({ kind: "page", loan, index: 0, byteLength: 1 }, new Uint8Array([7]), () => true);
  const abort = new AbortController();
  const terminal = exchange.cross({ kind: "complete", loan }, undefined, () => true, abort.signal);
  await new Promise(resolve => setTimeout(resolve, 0));
  abort.abort(new Error("cancelled by user"));
  await expect(terminal).rejects.toThrow("cancelled by user");
  expect(seen.filter(row => row.frame?.kind === "complete")).toHaveLength(1);
  expect(seen.filter(row => row.kind === "signed-original-media-applied")).toHaveLength(0);
  expect(published).toBe(2);
});
