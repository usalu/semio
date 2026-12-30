import byteReference from "../../../../../🔌️plugin/🧵️instance/🔌️plugin-app-impl/🧪️current-byte-references.json";
import { expect, test } from "bun:test";
import { ReservationActionDispatch } from "../🟦️.ts";
import { ReservationTurnEffects } from "../../📤️turn-effects/🟦️.ts";

const owner = { spaceId: "space", documentId: "book", clientInstanceId: "client", verifiedSurfaceId: "surface", activationGeneration: "2", surfaceKey: "sheet", surfaceRevision: 3 };
const request = { kind: "browser-actor-document-query" as const, owner, sequence: 1, capability: "xlsx.formula-preview.v1", payload: "{}" };

function setup(answer = "6") {
  const child = {};
  const scheduled: unknown[] = [];
  const events: unknown[][] = [];
  let release: (() => void) | undefined;
  let delay = false;
  let pendingTurns = 0;
  let entered: (() => void) | undefined;
  const started = new Promise<void>(resolve => { entered = resolve; });
  const session = {
    pendingUiPatch: null, viewRefresh: null as Promise<unknown> | null, child, closed: false,
    lease: { fields: () => ({ scope: { spaceId: "space", documentId: "book" }, surface: { surfaceId: "surface" } }) },
    renderedSurfaceRevisions: new Map([["sheet", 3]]), generation: 2n,
    documentBinding: {}, documentBindingGeneration: 1n, documentBackboneReady: true,
    artifact: { openClientInstanceId: "client", artifactBootstrap: null, artifactRebootstrapRequired: false, requiredTailFrontier: null },
    coldApplied: {}, coldTransfer: null, localEffectTail: Promise.resolve(), localEffectFailure: null,
  };
  const hub = {
    session, backbone: { assertDocumentOwnerCurrent() {} }, links: { schedule(value: unknown) { scheduled.push(value); } },
    lanes: {
      async enqueueTurn<T>(work: () => Promise<T>) { return work(); },
      async invokePoll(_child: unknown, input: unknown[]) {
        events.push(input);
        entered?.();
        if (delay) {
          delay = false;
          await new Promise<void>(resolve => { release = resolve; });
        }
        if (pendingTurns-- > 0) return { status: { tag: "more-work" }, effects: [] };
        return { status: { tag: "idle" }, effects: [
          { tag: "link-resolve", val: "retained-effect" },
          { tag: "respond", val: { req: (1n << 63n) | 1n, outcome: { tag: "ok", val: new TextEncoder().encode(answer) } } },
        ] };
      },
    },
  } as unknown as ConstructorParameters<typeof ReservationActionDispatch>[0];
  const effects = new ReservationTurnEffects(hub);
  Object.assign(hub, { patches: { async reconcileUiPatches(raw: never, _child: unknown, current: () => void, _mode: unknown, _reply: unknown, _observe: unknown, respond: Parameters<typeof effects.routeTurnEffects>[4]) {
    current();
    await effects.routeTurnEffects(raw, "ordinary", undefined, false, respond);
    return { moreWork: (raw as { status: { tag: string } }).status.tag === "more-work", mutations: 0 };
  } } });
  return { dispatch: new ReservationActionDispatch(hub), session, events, scheduled, started, defer: () => { delay = true; }, moreWork: (turns: number) => { pendingTurns = turns; }, release: () => release?.() };
}

test("document query uses the mounted instance and routes other effects", async () => {
  const state = setup();
  expect(await state.dispatch.queryDocument(request, new AbortController().signal)).toBe("6");
  expect(state.scheduled).toEqual(["retained-effect"]);
  expect(state.events).toHaveLength(1);
  expect(state.events[0]).toEqual([{ tag: "request", val: { req: (1n << 63n) | 1n, params: { origin: { tag: "plugin-instance", val: 0 }, capability: request.capability, payload: Array.from(new TextEncoder().encode(request.payload)) } } }]);
});

test("document query rejects foreign and stale painted owners", async () => {
  for (const change of [{ spaceId: "other" }, { documentId: "other" }, { clientInstanceId: "other" }, { verifiedSurfaceId: "other" }, { activationGeneration: "3" }, { surfaceKey: "other" }, { surfaceRevision: 2 }]) {
    const state = setup();
    await expect(state.dispatch.queryDocument({ ...request, owner: { ...owner, ...change } }, new AbortController().signal)).rejects.toThrow("document-query-owner-mismatch");
    expect(state.events).toHaveLength(0);
  }
});

test("cancellation drains an issued response and suppresses delivery", async () => {
  const state = setup();
  state.defer();
  const abort = new AbortController();
  const pending = state.dispatch.queryDocument(request, abort.signal);
  await state.started;
  abort.abort();
  state.release();
  expect(await pending).toBeUndefined();
  expect(state.scheduled).toEqual(["retained-effect"]);
  const before = setup();
  expect(await before.dispatch.queryDocument(request, abort.signal)).toBeUndefined();
  expect(before.events).toHaveLength(0);
});

test("the signed reservation carries compact byte-reference authorization to the painted actor", async () => {
  for (const [payload, receipt] of [[byteReference.identityRequest, byteReference.identityReceipt], [byteReference.rootRequest, byteReference.rootReceipt]] as const) {
    const state = setup(JSON.stringify(receipt));
    const requested = { ...request, capability: byteReference.actorCapability, payload };
    expect(await state.dispatch.queryDocument(requested, new AbortController().signal)).toBe(JSON.stringify(receipt));
    expect(state.events).toEqual([[{
      tag: "request",
      val: { req: (1n << 63n) | 1n, params: { origin: { tag: "plugin-instance", val: 0 }, capability: requested.capability, payload: Array.from(new TextEncoder().encode(payload)) } },
    }]]);
    await expect(state.dispatch.queryDocument({ ...requested, owner: { ...owner, surfaceRevision: 4 } }, new AbortController().signal)).rejects.toThrow("document-query-owner-mismatch");
    expect(state.events).toHaveLength(1);
  }
});

test("an in-flight current-byte query cannot route effects after its document binding changes", async () => {
  for (const change of ["client", "binding", "generation"] as const) {
    const state = setup(JSON.stringify(byteReference.identityReceipt));
    state.defer();
    const pending = state.dispatch.queryDocument({ ...request, capability: byteReference.actorCapability, payload: byteReference.identityRequest }, new AbortController().signal);
    await state.started;
    if (change === "client") state.session.artifact.openClientInstanceId = "reopened";
    else if (change === "binding") state.session.documentBinding = {};
    else state.session.documentBindingGeneration++;
    state.release();
    await expect(pending).rejects.toThrow("document-query-owner-mismatch");
    expect(state.scheduled).toEqual([]);
  }
});

test("cancellation releases a query waiting for a refresh without polling", async () => {
  const state = setup();
  state.session.viewRefresh = new Promise(() => {});
  const abort = new AbortController();
  const result = state.dispatch.queryDocument(request, abort.signal);
  abort.abort();
  expect(await result).toBeUndefined();
  expect(state.events).toHaveLength(0);
}, 100);

test("cancellation stops at the boundary following an issued more-work turn", async () => {
  const state = setup();
  state.defer();
  state.moreWork(1);
  const abort = new AbortController();
  const result = state.dispatch.queryDocument(request, abort.signal);
  await state.started;
  abort.abort();
  state.release();
  expect(await result).toBeUndefined();
  expect(state.events).toHaveLength(1);
});
