import { expect, test } from "bun:test";
import { blake3 } from "@noble/hashes/blake3.js";
import { BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION } from "@semio-tech/framework/browser-bundle/action-handoff";
import { OperationCompletionRegistry } from "../operation-completions.ts";
import { ReservationCurrentByteRanges } from "../current-byte-ranges.ts";
import lifetime from "./current-byte-range-lifetime.json";

const bytes = Uint8Array.of(12, 14, 17, 19, 21);
const reference = `${Buffer.from(blake3(bytes)).toString("hex")}:${bytes.length}b`;
const owner = {
  scope: { spaceId: "space", documentId: "block" },
  verifiedSurfaceId: "surface", appChannelVersion: BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION,
  activationGeneration: "4", instanceId: 0, surfaceRevision: 3, actionSequence: 11,
} as const;
const request = { req: 9n, operation: 17n, generation: 6n, revision: "a1".repeat(32), url: `semio-blob:${reference}`, from: 1, to: 4 };

function mountedHost(changeOnQuery = 0, start = true, readBytes: (signal: AbortSignal) => Promise<Uint8Array> = async () => bytes, beforePublish?: (req: bigint) => Promise<void>) {
  const operationCompletions = new OperationCompletionRegistry(), child = {};
  if (start) operationCompletions.started(child, owner, { operationId: "17", generation: "6" });
  const session = {
    operationCompletions, child, documentBinding: {}, documentBindingGeneration: 1n,
    artifact: { openClientInstanceId: "client" }, generation: 4n, closed: false,
    abort: new AbortController(), windowKindId: "world", renderedSurfaceRevisions: new Map([["world", 3]]),
  };
  let queued = Promise.resolve<unknown>(undefined);
  let queries = 0, reads = 0, turns = 0, inTurn = false;
  const thirdTurn = Promise.withResolvers<void>();
  type Response = { tag: string; val: Uint8Array };
  const responses = new Map<bigint, PromiseWithResolvers<Response>>();
  const response = (req: bigint) => {
    const entry = responses.get(req) ?? Promise.withResolvers<Response>();
    responses.set(req, entry);
    return entry;
  };
  const completion = response(request.req);
  const host = new ReservationCurrentByteRanges({
    session,
    backbone: { assertDocumentOwnerCurrent() {} },
    actions: { async queryRangeReceiptInTurn(query: unknown, payload: string) {
      expect(inTurn).toBe(true);
      expect(query).toEqual({ ...owner.scope, verifiedSurfaceId: "surface", activationGeneration: "4", clientInstanceId: "client", surfaceKey: "world", surfaceRevision: 3 });
      return JSON.stringify({
        version: 1, generation: "4", incarnation: "1",
        revision: ++queries === changeOnQuery ? "b2".repeat(32) : request.revision,
        references: payload === "identity" ? [] : [reference],
      });
    } },
    lanes: {
      enqueueTurn<T>(work: () => Promise<T>) {
        const admitted = queued.then(async () => {
          expect(inTurn).toBe(false);
          inTurn = true;
          try { return await work(); }
          finally {
            inTurn = false;
            if (++turns === 3) thirdTurn.resolve();
          }
        });
        queued = admitted.catch(() => undefined);
        return admitted;
      },
      async invokePoll(_child: object, events: [{ val: { req: bigint; outcome: { tag: string; val: Uint8Array } } }]) {
        expect(inTurn).toBe(true);
        expect(_child).toBe(child);
        const { req, outcome: { tag, val } } = events[0].val;
        await beforePublish?.(req);
        response(req).resolve({ tag, val: val.slice() });
        return {};
      },
    },
    patches: { async driveTurnResult() {} },
    retirement: { close() { completion.reject(Error("actor closed")); } },
  } as never, async (_hash, signal) => {
    expect(inTurn).toBe(false);
    reads++;
    return readBytes(signal);
  });
  return { host, child, operationCompletions, completion, response, thirdTurn: thirdTurn.promise, counts: () => ({ queries, reads }) };
}

test("a parked read releases the turn lane for storage and proves the document again before completion", async () => {
  const state = mountedHost();
  state.host.schedule(state.child as never, request);
  expect(await state.completion.promise).toEqual({ tag: "ok", val: Uint8Array.of(14, 17, 19) });
  expect(state.counts()).toEqual({ queries: 4, reads: 1 });
});

test("a revision change in the final admitted turn suppresses bytes even after the read succeeded", async () => {
  const state = mountedHost(4);
  state.host.schedule(state.child as never, request);
  expect((await state.completion.promise).tag).toBe("fault");
  expect(state.counts()).toEqual({ queries: 4, reads: 1 });
});

test("guest-provided operation fields do not authorize any queries or storage reads", async () => {
  const state = mountedHost(0, false);
  state.host.schedule(state.child as never, request);
  expect((await state.completion.promise).tag).toBe("fault");
  expect(state.counts()).toEqual({ queries: 0, reads: 0 });
});

test("an observed terminal aborts an in-flight storage read without publishing a completion", async () => {
  const started = Promise.withResolvers<AbortSignal>();
  const load = Promise.withResolvers<Uint8Array>();
  const state = mountedHost(0, true, async (signal) => {
    started.resolve(signal);
    return await load.promise;
  });
  let published = false;
  void state.completion.promise.then(() => { published = true; });
  state.host.schedule(state.child as never, request);
  const signal = await started.promise;
  expect(signal.aborted).toBe(false);
  state.operationCompletions.observe(state.child, { receiver: 0, operation: request.operation, generation: request.generation, sequence: 4, attempt: 1 }, {});
  expect(signal.aborted).toBe(true);
  load.resolve(bytes);
  await state.thirdTurn;
  expect(published).toBe(false);
  expect(state.counts()).toEqual({ queries: 2, reads: 1 });
});

test("range saturation refuses only the excess request and retains existing reads", async () => {
  const full = Promise.withResolvers<void>(), finish = Promise.withResolvers<Uint8Array>();
  let inStorage = 0;
  const state = mountedHost(0, true, async () => {
    if (++inStorage === 4) full.resolve();
    return finish.promise;
  });
  const reqs = [9n, 10n, 11n, 12n, 13n];
  try {
    for (const req of reqs) state.host.schedule(state.child as never, { ...request, req });
    await full.promise;
    expect((await state.response(13n).promise).tag).toBe("fault");
    expect(inStorage).toBe(4);
  } finally { finish.resolve(bytes); }
  const done = await Promise.all(reqs.slice(0, 4).map(req => state.response(req).promise));
  expect(done.map(response => response.tag)).toEqual(["ok", "ok", "ok", "ok"]);
});


test("range admission holds the page budget through queued receipt publication", async () => {
  const full = Promise.withResolvers<void>();
  const finishReads = Promise.withResolvers<Uint8Array>();
  const firstPublication = Promise.withResolvers<void>();
  const resumePublication = Promise.withResolvers<void>();
  let startedReads = 0;
  const accepted = lifetime.accepted.map(BigInt);
  const extra = BigInt(lifetime.excess);
  const replacement = BigInt(lifetime.afterPublication);
  const state = mountedHost(0, true, async () => {
    if (++startedReads === accepted.length) full.resolve();
    return finishReads.promise;
  }, async (req) => {
    if (!accepted.includes(req)) return;
    firstPublication.resolve();
    await resumePublication.promise;
  });

  try {
    for (const req of accepted) state.host.schedule(state.child as never, { ...request, req });
    await full.promise;
    finishReads.resolve(bytes);
    await firstPublication.promise;
    state.host.schedule(state.child as never, { ...request, req: extra });
  } finally {
    finishReads.resolve(bytes);
    resumePublication.resolve();
  }

  expect((await state.response(extra).promise).tag).toBe("fault");
  const done = await Promise.all(accepted.map(req => state.response(req).promise));
  expect(done.map(response => response.tag)).toEqual(accepted.map(() => "ok"));
  expect(startedReads).toBe(accepted.length);
  state.host.schedule(state.child as never, { ...request, req: replacement });
  expect((await state.response(replacement).promise).tag).toBe("ok");
  expect(startedReads).toBe(accepted.length + 1);
});
