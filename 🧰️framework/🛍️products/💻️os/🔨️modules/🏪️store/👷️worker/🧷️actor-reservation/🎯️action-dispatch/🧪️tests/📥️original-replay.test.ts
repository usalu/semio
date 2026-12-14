import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { decodeBackboneWorkerRequest, encodeBackboneWorkerResponse } from "@semio-tech/framework/backbone";
import { signedOriginalMediaExchange } from "../../../../../📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧵️backbone-worker/📥️signed-original-media/🟦️.ts";
import { KernelOriginalBootstrapStock, RootOriginalBootstrapOwner } from "@semio-tech/framework-actor/retained-turn/bootstrap";
import { ReservationActionDispatch } from "../🟦️.ts";
import { SignedOriginalMediaOwner } from "../../📥️original-media/🟦️.ts";
import issued from "../../📥️original-media/🧬️schema/🧫️fixture.json" with { type: "json" };

test("accepted mutating terminal retries return one retained result without a second guest crossing", async () => {
  const child = {}, media = new SignedOriginalMediaOwner(issued.loan.documentId, () => ({ child, bindingGeneration: 1n, closed: false }));
  media.register(issued, 4); media.open(issued);
  const session = { child, originalMedia: media, pendingUiPatch: null, viewRefresh: null, artifact: { docAbort: { signal: { aborted: true } } } };
  let phase = "", terminalCalls = 0;
  const turn = (kind: string, pageIndex: number | null) => ({ status: { tag: "idle" }, commandIngress: { kind: 0, originalMediaAck: { loan: issued.loan, owner: 0n, seq: 4n, kind: issued.kind, extent: 1, phase: kind, pageIndex, result: "accepted" } } });
  const hub: any = { session, backbone: { assertDocumentOwnerCurrent() {} }, lanes: { enqueueTurn: (work: any) => work(), invokePoll: async (_child: any, events: any[]) => { phase = events[0].val.control.tag; if (phase === "complete") terminalCalls++; return turn(phase, null); }, invokeCommandPage: async (_child: any, page: any) => turn("page", page.cursor.pageIndex) }, patches: { driveTurnResult: async (result: any, _child: any, _current: any, _publication: any, _reply: any, observe: any) => { observe(result); return phase === "complete" ? 1 : 0; } }, surfaces: { refreshDocumentSurfaces: async () => {} }, retirement: { close() {} } };
  const grant = { maximumItems: 40, maximumCopyBytes: 20_000_000, maximumCapacityBytes: 6_000_000, maximumReleaseBytes: 6_000_000, maximumDepth: 4 };
  const resources = { grant, fuel: 40, maximumElapsedUs: 1_000_000n };
  const stock = new KernelOriginalBootstrapStock({ stock: { grant: { ...grant, maximumItems: 80, maximumCopyBytes: 40_000_000, maximumCapacityBytes: 12_000_000, maximumReleaseBytes: 12_000_000 }, fuel: 80, maximumElapsedUs: 1_000_000n }, operation: resources });
  const action = new ReservationActionDispatch(hub, () => new RootOriginalBootstrapOwner(stock));
  await action.crossOriginalMedia(issued, { kind: "begin", name: "a.png", mediaType: "image/png", byteLength: 1 });
  phase = "page"; await action.crossOriginalMedia(issued, { kind: "page", index: 0, bytes: [7] });
  const first = await action.crossOriginalMedia(issued, { kind: "complete" }, "terminal-1");
  const retry = await action.crossOriginalMedia(issued, { kind: "complete" }, "terminal-1");
  const db = new Database(":memory:"); try { db.run("CREATE TABLE applied(step TEXT PRIMARY KEY, mutations INTEGER NOT NULL)"); db.run("INSERT INTO applied VALUES (?, ?)", "complete", 1); expect(db.query("SELECT mutations FROM applied WHERE step=?").get("complete")).toEqual({ mutations: first.mutationCount }); } finally { db.close(); }
  expect(retry).toEqual(first); expect(terminalCalls).toBe(1);
  await expect(action.settleOriginalMedia(issued, "other")).rejects.toThrow();
  await action.settleOriginalMedia(issued, "terminal-1");
  await action.settleOriginalMedia(issued, "terminal-1");
  expect(stock.liveSources).toBe(0);
  await expect(action.crossOriginalMedia(issued, { kind: "complete" }, "terminal-1")).rejects.toThrow();
  await expect(action.crossOriginalMedia(issued, { kind: "complete" }, "foreign-terminal")).rejects.toThrow();
  expect(terminalCalls).toBe(1);
  expect(() => media.register(issued, 5)).toThrow("loan-reused");
  expect(() => media.register({ ...issued, maximumFileBytes: issued.maximumFileBytes + 1 }, 5)).toThrow("loan-reused");
  expect(() => media.register({ ...issued, loan: { ...issued.loan, operationId: "0000000000000003" } }, 5)).not.toThrow();
});

test("encoded Renderer exchange publishes and acknowledges one paid Worker terminal", async () => {
 const child = {}, media = new SignedOriginalMediaOwner(issued.loan.documentId, () => ({ child, bindingGeneration: 1n, closed: false })); media.register(issued, 4);
 const session = { child, originalMedia: media, pendingUiPatch: null, viewRefresh: null, artifact: { docAbort: { signal: { aborted: true } } } }; let phase = "", terminalCalls = 0, replayed = 0, dropTerminal = true, dropApplied = true;
 const turn = (kind: string, pageIndex: number | null) => ({ status: { tag: "idle" }, commandIngress: { kind: 0, originalMediaAck: { loan: issued.loan, owner: 0n, seq: 4n, kind: issued.kind, extent: 1, phase: kind, pageIndex, result: "accepted" } } });
 const hub: any = { session, backbone: { assertDocumentOwnerCurrent() {} }, lanes: { enqueueTurn: (work: any) => work(), invokePoll: async (_child: any, events: any[]) => { phase = events[0].val.control.tag; if (phase === "complete") terminalCalls++; return turn(phase, null); }, invokeCommandPage: async (_child: any, page: any) => turn("page", page.cursor.pageIndex) }, patches: { driveTurnResult: async (result: any, _child: any, _current: any, _publication: any, _reply: any, observe: any) => { observe(result); return phase === "complete" ? 1 : 0; } }, surfaces: { refreshDocumentSurfaces: async () => {} }, retirement: { close() {} } };
 const grant = { maximumItems: 40, maximumCopyBytes: 20_000_000, maximumCapacityBytes: 6_000_000, maximumReleaseBytes: 6_000_000, maximumDepth: 4 }, resources = { grant, fuel: 40, maximumElapsedUs: 1_000_000n };
 const stock = new KernelOriginalBootstrapStock({ stock: resources, operation: resources }), action = new ReservationActionDispatch(hub, () => new RootOriginalBootstrapOwner(stock));
 const listeners = new Set<(event: any) => void>(), seen: any[] = [];
 const worker = { addEventListener: (kind: string, fn: any) => { if (kind === "message") listeners.add(fn); }, removeEventListener: (kind: string, fn: any) => { if (kind === "message") listeners.delete(fn); }, postMessage: (message: any) => { const request = decodeBackboneWorkerRequest(message.wire) as any; seen.push(request); void (async () => { let status = "accepted", result = { mutationCount: 0, hostEffects: [], historyPatches: [] }; if (request.kind === "signed-original-media-open") { await action.openOriginalMedia(request.issued); status = "opened"; } else if (request.kind === "signed-original-media-applied") await action.settleOriginalMedia(request.issued, request.requestId); else { if (request.frame.kind === "page") phase = "page"; result = await action.crossOriginalMedia(request.issued, request.frame, request.requestId); if (request.frame.kind === "complete") { if (dropTerminal) { dropTerminal = false; return; } replayed++; } } if (request.kind === "signed-original-media-applied" && dropApplied) { dropApplied = false; return; } const reply = { kind: "signed-original-media-reply", spaceId: request.spaceId, documentId: request.documentId, clientInstanceId: request.clientInstanceId, requestId: request.requestId, status, ...result }; for (const receive of listeners) receive({ data: { wire: encodeBackboneWorkerResponse(reply as any) } }); })(); } };
 let publications = 0; const exchange = signedOriginalMediaExchange(worker as any, { spaceId: "s", documentId: issued.loan.documentId, clientInstanceId: "c" }, issued, () => true, async () => { publications++; return "applied"; });
 await exchange.cross({ kind: "begin", loan: issued.loan, name: "a.png", mediaType: "image/png", byteLength: 1 }, undefined, () => true);
 await exchange.cross({ kind: "page", loan: issued.loan, index: 0, byteLength: 1 }, new Uint8Array([7]), () => true);
 await exchange.cross({ kind: "complete", loan: issued.loan }, undefined, () => true);
 const terminal = seen.find(row => row.frame?.kind === "complete"), applied = seen.find(row => row.kind === "signed-original-media-applied");
 expect(applied.requestId).toBe(terminal.requestId); expect(new Set(seen.filter(row => row.frame?.kind === "complete").map(row => row.requestId)).size).toBe(1); expect(seen.filter(row => row.kind === "signed-original-media-applied")).toHaveLength(2); expect(publications).toBe(3); expect(replayed).toBe(1); expect(terminalCalls).toBe(1); expect(stock.liveSources).toBe(0);
}, 20_000);
