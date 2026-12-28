import { beforeEach, describe, expect, it, vi } from "vitest";
import fixture from "../../../🖼️canvas-original/🔣️.json";
import closeCases from "./original-close-cases.json";

const h = vi.hoisted(() => ({ state: null as any, sent: [] as any[] }));
vi.mock("../../../🧾️document-state/🟦️.ts", () => ({ artifactState: () => h.state, post: () => {} }));
import { canvasOriginalFrame } from "../../../🖼️canvas-original/🟦️.ts";
import { ReservationOriginalReads } from "../🟦️.ts";
import { ReservationTurnEffects } from "../../📤️turn-effects/🟦️.ts";

describe("signed actor original close", () => {
  let reader: ReservationOriginalReads;
  let beginRetirement: () => void;
  const hash = Array(32).fill(fixture.hashByte), bytes = fixture.bytes;
  const effect = async (tag: string, val: Record<string, unknown> = {}) => {
    const result = await reader.handle({ tag, val: { req: 1n, ...val } } as never) as any;
    return result.val.outcome.val as Uint8Array;
  };
  beforeEach(() => {
    h.sent = [];
    h.state = { config: { documentId: "doc" }, openClientInstanceId: "client", frontier: { document_id: "doc", head_edit_ordinal: 0, head_edit_id: "", last_commit_seq: 0, chain_hash: Array(32).fill(0) }, hubActorReady: true, status: { remote: { kind: "live" } }, socket: { readyState: WebSocket.OPEN, send: (text: string) => h.sent.push(JSON.parse(text)), close: () => {} } };
    const session = { artifact: h.state, abort: new AbortController(), closed: false, child: {}, documentBindingGeneration: 1n, documentBinding: {}, documentBackboneReady: true, scope: { spaceId: "space", documentId: "doc" } };
    beginRetirement = () => { session.closed = true; session.documentBackboneReady = false; };
    reader = new ReservationOriginalReads({ session, backbone: { assertDocumentOwnerCurrent() {} } } as never);
  });
  it("returns a typed original completion through the actor turn effect router", async () => {
    const session = { localEffectTail: Promise.resolve(), localEffectFailure: null };
    const router = new ReservationTurnEffects({ session, originals: reader } as never);
    const req = 21n;
    const routed = await router.routeTurnEffects({
      status: { tag: "idle" },
      effects: [{ tag: "document-original-open", val: { req, documentId: "doc", link: "image", expectedHash: hash } }],
    } as never);
    expect(routed.acknowledgements).toHaveLength(1);
    expect(routed.acknowledgements[0]).toMatchObject({ tag: "document-original-completed", val: { req, outcome: { tag: "ok" } } });
    expect(routed.hostEffects).toEqual([]);
  });
  it("delivers the second page before acknowledging the already-closed Hub source", async () => {
    const pending = await effect("document-original-open", { documentId: "doc", link: "image", expectedHash: hash });
    expect(pending[0]).toBe(0); const owner = new DataView(pending.buffer, pending.byteOffset).getBigUint64(1, true);
    const request_id = h.sent[0].OriginalOpen.request_id;
    canvasOriginalFrame(h.state, { OriginalOpened: { request_id, length: bytes.length, hash } });
    expect((await effect("document-original-poll", { owner }))[0]).toBe(1);
    for (let pass = 0; pass < 2; pass++) {
      expect((await effect("document-original-read", { owner, offset: 0, length: bytes.length }))[0]).toBe(0);
      canvasOriginalFrame(h.state, { OriginalPage: { request_id, offset: 0, bytes } });
      if (pass === 1) canvasOriginalFrame(h.state, { OriginalClosed: { request_id } });
      const page = await effect("document-original-poll", { owner });
      expect(page[0]).toBe(2); expect([...page.slice(19)]).toEqual(bytes);
    }
    const sent = h.sent.length;
    expect((await effect("document-original-close", { owner }))[0]).toBe(0);
    expect(h.sent).toHaveLength(sent);
    expect((await effect("document-original-poll", { owner }))[0]).toBe(4);
  });
  it("returns the Hub close failure instead of claiming closure", async () => {
    const pending = await effect("document-original-open", { documentId: "doc", link: "image", expectedHash: hash });
    const owner = new DataView(pending.buffer, pending.byteOffset).getBigUint64(1, true), request_id = h.sent[0].OriginalOpen.request_id;
    expect((await effect("document-original-close", { owner }))[0]).toBe(0);
    canvasOriginalFrame(h.state, { OriginalOpened: { request_id, length: bytes.length, hash } });
    canvasOriginalFrame(h.state, { OriginalError: { request_id, code: "Unavailable" } });
    expect([...await effect("document-original-poll", { owner })]).toEqual([5, 2]);
  });
  it("keeps the terminal Hub receipt when close arrives before the guest polls it", async () => {
    for (const row of closeCases.terminalBeforeClose) {
      const pending = await effect("document-original-open", { documentId: "doc", link: "image", expectedHash: hash });
      const owner = new DataView(pending.buffer, pending.byteOffset).getBigUint64(1, true);
      const request_id = h.sent.at(-1).OriginalOpen.request_id;
      canvasOriginalFrame(h.state, { OriginalError: { request_id, code: row.code } } as never);
      const sent = h.sent.length;
      expect((await effect("document-original-close", { owner }))[0]).toBe(0);
      expect(h.sent).toHaveLength(sent);
      expect([...await effect("document-original-poll", { owner })]).toEqual(row.receipt);
    }
  });
  it("keeps the signed caller pending until the Hub acknowledges cancellation", async () => {
    const pending = await effect("document-original-open", { documentId: "doc", link: "image", expectedHash: hash });
    const owner = new DataView(pending.buffer, pending.byteOffset).getBigUint64(1, true), request_id = h.sent[0].OriginalOpen.request_id;
    expect((await effect("document-original-close", { owner }))[0]).toBe(0);
    expect(h.sent.at(-1).OriginalCancel.request_id).toBe(request_id);
    expect([...await effect("document-original-open", { documentId: "doc", link: "image", expectedHash: hash })]).toEqual([5, 6]);
    canvasOriginalFrame(h.state, { OriginalProgress: { request_id, verified_bytes: 1, total_bytes: bytes.length } });
    canvasOriginalFrame(h.state, { OriginalClosed: { request_id } });
    expect((await effect("document-original-poll", { owner }))[0]).toBe(4);
    expect((await effect("document-original-open", { documentId: "doc", link: "image", expectedHash: hash }))[0]).toBe(0);
  });
  it("fences an in-flight page until cancellation settles and ignores stale frames after replacement", async () => {
    const first = await effect("document-original-open", { documentId: "doc", link: "image", expectedHash: hash });
    const owner = new DataView(first.buffer, first.byteOffset).getBigUint64(1, true), request_id = h.sent[0].OriginalOpen.request_id;
    canvasOriginalFrame(h.state, { OriginalOpened: { request_id, length: bytes.length, hash } });
    expect((await effect("document-original-poll", { owner }))[0]).toBe(closeCases.replacementOpenedTag);
    expect((await effect("document-original-read", { owner, offset: 0, length: bytes.length }))[0]).toBe(0);
    expect((await effect("document-original-close", { owner }))[0]).toBe(0);
    canvasOriginalFrame(h.state, { OriginalPage: { request_id, offset: 0, bytes } });
    expect([...await effect("document-original-open", { documentId: "doc", link: "image", expectedHash: hash })]).toEqual(closeCases.blockedOpen);
    canvasOriginalFrame(h.state, { OriginalClosed: { request_id } });
    expect((await effect("document-original-poll", { owner }))[0]).toBe(closeCases.closedTag);
    const second = await effect("document-original-open", { documentId: "doc", link: "image", expectedHash: hash });
    const next = new DataView(second.buffer, second.byteOffset).getBigUint64(1, true), next_id = h.sent.at(-1).OriginalOpen.request_id;
    expect(next_id).not.toBe(request_id);
    canvasOriginalFrame(h.state, { OriginalPage: { request_id, offset: 0, bytes } });
    canvasOriginalFrame(h.state, { OriginalClosed: { request_id } });
    canvasOriginalFrame(h.state, { OriginalOpened: { request_id: next_id, length: bytes.length, hash } });
    expect((await effect("document-original-poll", { owner: next }))[0]).toBe(1);
    expect((await effect("document-original-read", { owner: next, offset: 0, length: bytes.length }))[0]).toBe(0);
    canvasOriginalFrame(h.state, { OriginalPage: { request_id: next_id, offset: 0, bytes } });
    expect([...((await effect("document-original-poll", { owner: next })).slice(19))]).toEqual(bytes);
  });
  it("keeps retirement authority for the exact former child until the Hub confirms closure", async () => {
    await effect("document-original-open", { req: 41n, documentId: "doc", link: "image", expectedHash: hash });
    const request_id = h.sent[0].OriginalOpen.request_id;
    beginRetirement();
    const abandon = (openReq: bigint) => reader.handle({ tag: "document-original-abandon", val: { req: 42n, openReq } } as never, true);
    await expect(abandon(99n)).rejects.toThrow("signed-original-read.retirement-refused");
    const result = abandon(41n);
    expect(h.sent.at(-1).OriginalCancel.request_id).toBe(request_id);
    canvasOriginalFrame(h.state, { OriginalClosed: { request_id } });
    const completion = await result as any;
    expect(completion.tag).toBe("document-original-completed");
    expect([...completion.val.outcome.val]).toEqual(closeCases.reconciledOpen41);
  });
  it("reconciles the exact pending open only after the Hub closes it", async () => {
    await effect("document-original-open", { req: 41n, documentId: "doc", link: "image", expectedHash: hash });
    const request_id = h.sent[0].OriginalOpen.request_id;
    expect([...await effect("document-original-abandon", { req: 42n, openReq: 99n })]).toEqual([5, 5]);
    let settled = false;
    const abandoned = effect("document-original-abandon", { req: 43n, openReq: 41n }).then(value => { settled = true; return value; });
    await Promise.resolve();
    expect(settled).toBe(false);
    expect(h.sent.at(-1).OriginalCancel.request_id).toBe(request_id);
    canvasOriginalFrame(h.state, { OriginalOpened: { request_id, length: bytes.length, hash } });
    await Promise.resolve();
    expect(settled).toBe(false);
    canvasOriginalFrame(h.state, { OriginalClosed: { request_id } });
    const receipt = await abandoned;
    expect([...receipt]).toEqual(closeCases.reconciledOpen41);
    expect((await effect("document-original-open", { req: 44n, documentId: "doc", link: "image", expectedHash: hash }))[0]).toBe(0);
  });

});
