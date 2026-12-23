import { expect, test } from "bun:test";
import { typedOperationPageAnswerV1, typedOperationResult } from "@semio-tech/framework-actor/wire-turn";
import { scanTypedOperationPages, typedOperationAcknowledgements, TYPED_OPERATION_LANE_COMMIT_WITNESS } from "@semio-tech/framework-actor/wire-turn/turn-result";
import { ReservationSession } from "../../🗃️state/🟦️.ts";
import { ReservationTurnEffects } from "../🟦️.ts";

function effect(lane: number) {
  const body = new TextEncoder().encode('{"version":1,"kind":"fragment","operationId":"17","generation":"4","index":0,"bytes":[1]}');
  const magic = Buffer.from("semio.typed-operation-page.v1\0");
  const bytes = Buffer.alloc(magic.length + 30 + body.length);
  magic.copy(bytes);
  const head = magic.length;
  bytes.writeUInt32LE(0, head); bytes.writeBigUInt64LE(17n, head + 4); bytes.writeBigUInt64LE(99n, head + 12);
  bytes.writeUInt32LE(2, head + 20); bytes.writeUInt8(1, head + 24); bytes.writeUInt8(lane, head + 25); bytes.writeUInt32LE(body.length, head + 26); Buffer.from(body).copy(bytes, head + 30);
  return { tag: "send-message", val: { target: { tag: "shell", val: 0 }, payload: bytes } };
}

test("a lease without the negotiated commit witness refuses an encoded one without acknowledging or taking custody", async () => {
  const lease = { fields: () => ({ scope: { spaceId: "s", documentId: "d" }, surface: { windowKindId: "w" }, package: { executionProtocol: { appChannelVersion: 27 } } }), renderSurfaces: () => ({ windows: [], panels: [] }), browserActorCommitWitnessNegotiated: () => false };
  const session = new ReservationSession({ openClientInstanceId: "client" } as any, lease as any, {} as any, () => {}, () => 1n);
  const child = {}; session.child = child as any;
  const owner = { scope: { spaceId: "s", documentId: "d" }, verifiedSurfaceId: "v", appChannelVersion: 27 as const, activationGeneration: "1", instanceId: 0, surfaceRevision: 1, actionSequence: 1 };
  const receiver = session.witnessReceivers();
  receiver.reserve({ ...owner, kind: "browser-actor-action", payload: { kind: "app-command", bytes: [1] } }, child);
  expect(receiver.markDispatched(owner, child)).toBe(true);
  let acknowledgements = 0;
  const hub = { session, originals: { handle: async () => null }, uploads: { handle: async () => null }, lanes: { invokePoll: async () => { acknowledgements++; } } };
  const router = new ReservationTurnEffects(hub as any);
  const witness = effect(TYPED_OPERATION_LANE_COMMIT_WITNESS);
  expect(typedOperationResult(witness as any)?.token).toEqual({ receiver: 0, operation: 17n, generation: 99n, sequence: 2, attempt: 1 });
  const ordinary = await router.routeTurnEffects({ status: { tag: "idle" }, effects: [effect(10)] } as any);
  expect(ordinary.acknowledgements).toHaveLength(1);
  await expect(router.routeTurnEffects({ status: { tag: "idle" }, effects: [witness] } as any)).rejects.toThrow("commit-witness: guest delivery is not admitted");
  expect(acknowledgements).toBe(0);
  const result = { ...owner, kind: "browser-actor-action-result" as const, outcome: "guest-applied" as const, mutationCount: 0, commit: null, hostEffects: [], historyPatches: [], started: { operationId: "17", generation: "4" } };
  expect(receiver.bindStarted(owner, child, result.started)).toBe(true);
  expect(session.markWitnessReplyPosted(result)).toBe(true);
  expect(session.witnessEscrow().peek(owner, child)).toBeNull();
  session.abort.abort();
});

test("encoded page escrow waits for the exact posted birth without enabling guest routing", () => {
  const lease = { fields: () => ({ scope: { spaceId: "s", documentId: "d" }, surface: { windowKindId: "w" } }), renderSurfaces: () => ({ windows: [], panels: [] }) };
  const session = new ReservationSession({ openClientInstanceId: "client" } as any, lease as any, {} as any, () => {}, () => 1n);
  const child = {}; session.child = child as any;
  const owner = { scope: { spaceId: "s", documentId: "d" }, verifiedSurfaceId: "v", appChannelVersion: 27 as const, activationGeneration: "1", instanceId: 0, surfaceRevision: 1, actionSequence: 1 };
  const receiver = session.witnessReceivers(), escrow = session.witnessEscrow();
  receiver.reserve({ ...owner, kind: "browser-actor-action", payload: { kind: "app-command", bytes: [1] } }, child);
  expect(receiver.markDispatched(owner, child)).toBe(true);
  const page = typedOperationResult(effect(TYPED_OPERATION_LANE_COMMIT_WITNESS) as any)!;
  expect(escrow.hold({}, page)).toBe(false);
  expect(escrow.hold(child, page)).toBe(true);
  expect(escrow.peek(owner, child)).toBeNull();
  const result = { ...owner, kind: "browser-actor-action-result" as const, outcome: "guest-applied" as const, mutationCount: 0, commit: null, hostEffects: [], historyPatches: [], started: { operationId: "17", generation: "4" } };
  expect(receiver.bindStarted(owner, child, result.started)).toBe(true);
  expect(escrow.peek(owner, child)).toBeNull();
  expect(session.markWitnessReplyPosted(result)).toBe(true);
  expect(escrow.peek(owner, {})).toBeNull();
  expect(escrow.peek(owner, child)?.token).toEqual(page.token);
  session.abort.abort();
});

test("generic turn helpers cannot issue a committed-witness ACK", () => {
  const ordinary = effect(10);
  const witness = effect(TYPED_OPERATION_LANE_COMMIT_WITNESS);
  const page = typedOperationResult(witness)!;
  expect(page.token.operation).toBe(17n);
  expect(typedOperationAcknowledgements({ effects: [ordinary] })).toHaveLength(1);
  expect(() => typedOperationPageAnswerV1(page)).toThrow("commit-witness");
  expect(() => typedOperationAcknowledgements({ effects: [ordinary, witness] })).toThrow("commit-witness");
  expect(() => scanTypedOperationPages([ordinary, witness])).toThrow("commit-witness");
});

test("only the current negotiated turn source may hold a witness page", async () => {
  let approved = false;
  const lease = {
    fields: () => ({ scope: { spaceId: "s", documentId: "d" }, surface: { windowKindId: "w" } }),
    renderSurfaces: () => ({ windows: [], panels: [] }),
    browserActorCommitWitnessNegotiated: (candidate: object) => approved && candidate === child,
  };
  const child = {}, foreign = {};
  const session = new ReservationSession({ openClientInstanceId: "client" } as any, lease as any, {} as any, () => {}, () => 1n);
  session.child = child as any;
  const owner = { scope: { spaceId: "s", documentId: "d" }, verifiedSurfaceId: "v", appChannelVersion: 27 as const, activationGeneration: "1", instanceId: 0, surfaceRevision: 1, actionSequence: 1 };
  const request = { ...owner, kind: "browser-actor-action" as const, payload: { kind: "app-command" as const, bytes: [1] } };
  const started = { operationId: "17", generation: "4" };
  const result = { ...owner, kind: "browser-actor-action-result" as const, outcome: "guest-applied" as const, mutationCount: 0, commit: null, hostEffects: [], historyPatches: [], started };
  const receiver = session.witnessReceivers(), escrow = session.witnessEscrow();
  receiver.reserve(request, child);
  expect(receiver.markDispatched(owner, child)).toBe(true);
  const hub = { session, originals: { handle: async () => null }, uploads: { handle: async () => null } };
  const router = new ReservationTurnEffects(hub as any);
  const turn = { status: { tag: "idle" }, effects: [effect(TYPED_OPERATION_LANE_COMMIT_WITNESS)] } as any;
  const held = { child: child as any, assertCurrent: () => {} };
  let intercepted = 0;
  const intercept = () => { intercepted += 1; return true; };
  try {
    await expect(router.routeTurnEffects(turn, "ordinary", intercept, held)).rejects.toThrow("commit-witness");
    expect(intercepted).toBe(0);
    approved = true;
    await expect(router.routeTurnEffects(turn, "control", undefined, held)).rejects.toThrow("commit-witness");
    await expect(router.routeTurnEffects(turn, "ordinary", undefined, { ...held, child: foreign as any })).rejects.toThrow("commit-witness");
    await expect(router.routeTurnEffects(turn, "ordinary", undefined, { ...held, assertCurrent: () => { throw Error("retired source"); } })).rejects.toThrow("retired source");
    expect((await router.routeTurnEffects(turn, "ordinary", intercept, held)).acknowledgements).toEqual([]);
    expect(intercepted).toBe(0);
    expect(escrow.peek(owner, child)).toBeNull();
    expect(receiver.bindStarted(owner, child, started)).toBe(true);
    expect(session.markWitnessReplyPosted(result)).toBe(true);
    expect(escrow.peek(owner, child)?.token.operation).toBe(17n);
  } finally { session.abort.abort(); }
});
