import { encodeBackboneMessage } from "../../../../../../../../🔨️modules/🛰️backbone/🔀️message/🟦️.ts";
import {BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION} from "@semio-tech/framework/browser-bundle/action-handoff";
import { expect, test } from "bun:test";
import { encodeAppFrame, encodePackValue } from "../../../../../../🟦️";
import type { BrowserActorActionPublication } from "../../../🧩️actor-wire-helpers/🟦️.ts";
import { ReservationTurnEffects } from "../🟦️.ts";
import { OperationCompletionRegistry } from "../operation-completions.ts";
import { ReservationUiPatches } from "../../🩹️ui-patch-reconciliation/🟦️.ts";
import { ActorMutationBarrierV1 } from "../../🛑️mutation-barrier/🟦️.ts";
import { TYPED_OPERATION_LANE_FAULT, TYPED_OPERATION_LANE_TERMINAL } from "@semio-tech/framework-actor/wire-turn/turn-result";
import frontier from "./operation-artifact-frontier.json";

const started = { operationId: "18446744073709551615", generation: "2" };
const frame = (sequence: number, output: typeof started | null, invocationId: string) => encodeAppFrame({ Invocation: {
  in_reply_to: sequence, output: Array.from(encodePackValue(output)), diagnostics: [], ui_scope: [], history_patch: [], messages: [],
  mutations: Array.from(encodePackValue([])), inverse_group: Array.from(encodePackValue({ invocationId, mutations: [], inverseMutations: [] })),
} });
const turn = (...frames: Uint8Array[]) => ({ status: { tag: "idle" }, effects: frames.map(payload => ({ tag: "send-message", val: { target: { tag: "shell", val: 0 }, payload } })) });
const publication = (): BrowserActorActionPublication => ({ kind: "app-command", sequence: 7, frames: 0, commit: null, refusals: [], hostEffects: [], historyPatches: [] });

test("the verified child owns exactly one operation start for the addressed command", async () => {
  const child = {}, session = { child, localEffectTail: Promise.resolve(), localEffectFailure: null };
  const effects = new ReservationTurnEffects({ session } as never);
  const scope = { child: child as never, assertCurrent: () => {} }, mode = publication();
  const receipt = frame(7, started, `operation:${started.operationId}:${started.generation}`);
  const result = await effects.routeTurnEffects(turn(receipt), mode, undefined, scope);
  expect(result.publications).toBe(1);
  expect(mode.started).toEqual(started);
  await expect(effects.routeTurnEffects(turn(receipt), mode, undefined, scope)).rejects.toThrow("action-publication-mismatch");
  await expect(effects.routeTurnEffects(turn(receipt, receipt), publication(), undefined, scope)).rejects.toThrow("action-publication-mismatch");
  await expect(effects.routeTurnEffects(turn(receipt), publication(), undefined, { ...scope, child: {} as never })).rejects.toThrow("action-owner-mismatch");
  await expect(effects.routeTurnEffects(turn(receipt), { ...publication(), sequence: 8 }, undefined, scope)).rejects.toThrow("foreign frame");
  const ordinary = publication();
  await effects.routeTurnEffects(turn(frame(7, started, "ordinary:0")), ordinary, undefined, scope);
  expect(ordinary.started).toBeUndefined();
  const intent: BrowserActorActionPublication = { ...publication(), kind: "ui-intent" };
  expect((await effects.routeTurnEffects(turn(receipt), intent, undefined, scope)).publications).toBe(1);
  expect(intent.started).toEqual(started);
});

test("same-turn terminal is bound to the action and awaits the exact acknowledged page", async () => {
  const child = {}, registry = new OperationCompletionRegistry();
  const session = { child, operationCompletions: registry, localEffectTail: Promise.resolve(), localEffectFailure: null };
  const effects = new ReservationTurnEffects({ session } as never);
  const owner = { scope: { spaceId: "s", documentId: "d" }, verifiedSurfaceId: "v", appChannelVersion: BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION, activationGeneration: "2", instanceId: 0, surfaceRevision: 3, actionSequence: 7 } as const;
  const header = Buffer.alloc(30);
  header.writeUInt32LE(0, 0); header.writeBigUInt64LE(BigInt(started.operationId), 4); header.writeBigUInt64LE(BigInt(started.generation), 12); header.writeUInt32LE(8, 20); header[24] = 1; header[25] = TYPED_OPERATION_LANE_TERMINAL;
  const terminal = Buffer.concat([Buffer.from("semio.typed-operation-page.v1\0"), header]);
  const result = await effects.routeTurnEffects(turn(frame(7, started, `operation:${started.operationId}:${started.generation}`), terminal), { ...publication(), owner: owner as never }, undefined, { child: child as never, assertCurrent: () => {} });
  expect(result.refusals).toEqual([]);
  expect(result.acknowledgements).toHaveLength(1);
  expect(registry.confirm(child, result.acknowledgements[0] as object)).toBeUndefined();
  expect(registry.markPosted(child, { ...owner, kind: "browser-actor-action-result", outcome: "guest-applied", started } as never)).toEqual({ ...owner, kind: "browser-actor-operation-completion", started });
  header[25] = TYPED_OPERATION_LANE_FAULT;
  const unknown = Buffer.concat([Buffer.from("semio.typed-operation-page.v1\0"), header]);
  const unknownResult = await effects.routeTurnEffects(turn(unknown), "ordinary", undefined, { child: {} as never, assertCurrent: () => {} });
  expect(unknownResult.refusals).toHaveLength(1);
});

test("later fault preserves the guest bytes for the opted-in operation", async () => {
  const child = {}, registry = new OperationCompletionRegistry();
  const session = { child, operationCompletions: registry, localEffectTail: Promise.resolve(), localEffectFailure: null };
  const effects = new ReservationTurnEffects({ session } as never);
  const owner = { scope: { spaceId: "s", documentId: "d" }, verifiedSurfaceId: "v", appChannelVersion: BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION, activationGeneration: "2", instanceId: 0, surfaceRevision: 3, actionSequence: 7 } as const;
  await effects.routeTurnEffects(turn(frame(7, started, `operation:${started.operationId}:${started.generation}`)), { ...publication(), owner: owner as never }, undefined, { child: child as never, assertCurrent: () => {} });
  const raw = '{"code":"draw-fault","message":"bad stroke"}', body = Buffer.from(raw), header = Buffer.alloc(30);
  header.writeBigUInt64LE(BigInt(started.operationId), 4); header.writeBigUInt64LE(BigInt(started.generation), 12); header.writeUInt32LE(5, 20); header[24] = 1; header[25] = TYPED_OPERATION_LANE_FAULT; header.writeUInt32LE(body.length, 26);
  const page = Buffer.concat([Buffer.from("semio.typed-operation-page.v1\0"), header, body]);
  const result = await effects.routeTurnEffects(turn(page), "ordinary", undefined, { child: child as never, assertCurrent: () => {} });
  expect(result.refusals).toEqual([]);
  registry.confirm(child, result.acknowledgements[0] as object);
  expect(registry.markPosted(child, { ...owner, kind: "browser-actor-action-result", outcome: "guest-applied", started } as never)).toEqual({ ...owner, kind: "browser-actor-operation-completion", started, fault: raw });
});


test("real turn effects transfer admitted accounting to an observed started operation",async()=>{
 const child={},registry=new OperationCompletionRegistry(),barrier=new ActorMutationBarrierV1(8),root=barrier.admit()!;
 const effects=new ReservationTurnEffects({session:{child,operationCompletions:registry,localEffectTail:Promise.resolve(),localEffectFailure:null}} as never);
 const owner={scope:{spaceId:"s",documentId:"d"},verifiedSurfaceId:"v",appChannelVersion: BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION,activationGeneration:"2",instanceId:0,surfaceRevision:3,actionSequence:7} as const;
 const header=Buffer.alloc(30);header.writeBigUInt64LE(BigInt(started.operationId),4);header.writeBigUInt64LE(BigInt(started.generation),12);header.writeUInt32LE(8,20);header[24]=1;header[25]=TYPED_OPERATION_LANE_TERMINAL;
 const terminal=Buffer.concat([Buffer.from("semio.typed-operation-page.v1\0"),header]);
 const result=await effects.routeTurnEffects(turn(frame(7,started,`operation:${started.operationId}:${started.generation}`),terminal),{...publication(),owner:owner as never,accounting:root},undefined,{child:child as never,assertCurrent:()=>{}});
 root.finish(true);const pause=barrier.pause()!,wait=pause.wait(new AbortController().signal);let ready=false;void wait.then(v=>{ready=v});registry.confirm(child,result.acknowledgements[0] as object);await Promise.resolve();expect(ready).toBe(false);registry.markPosted(child,{...owner,kind:"browser-actor-action-result",outcome:"guest-applied",started} as never);expect(await wait).toBe(true);pause.release();
});
test("an unobserved real operation never grants the incomplete barrier readiness",async()=>{
 const child={},barrier=new ActorMutationBarrierV1(8),root=barrier.admit()!,effects=new ReservationTurnEffects({session:{child,localEffectTail:Promise.resolve(),localEffectFailure:null}} as never);
 await effects.routeTurnEffects(turn(frame(7,started,`operation:${started.operationId}:${started.generation}`)),{...publication(),accounting:root},undefined,{child:child as never,assertCurrent:()=>{}});root.finish(true);const pause=barrier.pause()!;expect(await pause.wait(new AbortController().signal)).toBe(false);pause.release();expect(barrier.admit()).not.toBeNull();barrier.close();
});

test("unobserved UI intent tracks terminal internally without changing guest fault routing",async()=>{
 const child={},registry=new OperationCompletionRegistry(),barrier=new ActorMutationBarrierV1(8),root=barrier.admit()!,effects=new ReservationTurnEffects({session:{child,operationCompletions:registry,localEffectTail:Promise.resolve(),localEffectFailure:null}} as never);
 const owner={scope:{spaceId:"s",documentId:"d"},verifiedSurfaceId:"v",appChannelVersion: BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION,activationGeneration:"2",instanceId:0,surfaceRevision:3,actionSequence:7} as const;
 const body=Buffer.from('{"code":"draw-fault","message":"bad stroke"}'),header=Buffer.alloc(30);header.writeBigUInt64LE(BigInt(started.operationId),4);header.writeBigUInt64LE(BigInt(started.generation),12);header.writeUInt32LE(5,20);header[24]=1;header[25]=TYPED_OPERATION_LANE_FAULT;header.writeUInt32LE(body.length,26);
 const page=Buffer.concat([Buffer.from("semio.typed-operation-page.v1\0"),header,body]);const mode={...publication(),kind:"ui-intent" as const,accounting:root,accountingOwner:owner as never};const result=await effects.routeTurnEffects(turn(frame(7,started,`operation:${started.operationId}:${started.generation}`),page),mode,undefined,{child:child as never,assertCurrent:()=>{}});
 expect(result.refusals).toHaveLength(1);root.finish(true);const pause=barrier.pause()!,wait=pause.wait(new AbortController().signal);let ready=false;void wait.then(v=>{ready=v});expect(registry.confirm(child,result.acknowledgements[0] as object)).toBeUndefined();await Promise.resolve();expect(ready).toBe(false);expect(registry.markPosted(child,{...owner,kind:"browser-actor-action-result",outcome:"guest-applied",started} as never)).toBeUndefined();expect(await wait).toBe(true);pause.release();
});

test("a range emitted before the signed start is routed only after the operation is owned", async () => {
  const child = {}, registry = new OperationCompletionRegistry();
  const session = { child, operationCompletions: registry, localEffectTail: Promise.resolve(), localEffectFailure: null };
  const captured: bigint[] = [];
  const currentByteRanges = {
    schedule(source: object, request: { req: bigint; operation: bigint; generation: bigint }) {
      expect(registry.captureDocumentRead(source, request.operation, request.generation)?.active()).toBe(true);
      captured.push(request.req);
    },
  };
  const effects = new ReservationTurnEffects({ session, currentByteRanges } as never);
  const scope = { child: child as never, assertCurrent: () => {} };
  const owner = { scope: { spaceId: "s", documentId: "d" }, verifiedSurfaceId: "v", appChannelVersion: BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION, activationGeneration: "2", instanceId: 0, surfaceRevision: 3, actionSequence: 7 } as const;
  const mode = { ...publication(), owner: owner as never };
  const operation = BigInt(started.operationId), generation = BigInt(started.generation);
  const page = turn(frame(7, started, `operation:${operation}:${generation}`));
  const effect = { tag: "current-byte-range", val: { req: 2n, operation, generation, revision: new Uint8Array(32), url: `semio-blob:${"f".repeat(64)}:8b`, offset: 1n, length: 4 } };
  const withRange = { ...page, effects: [effect, ...page.effects] };
  await effects.routeTurnEffects(withRange, mode, undefined, scope);
  expect(captured).toEqual([2n]);
  await expect(effects.routeTurnEffects({ ...page, effects: [effect] }, "ordinary", undefined, { ...scope, child: {} as never })).rejects.toThrow("current-byte-range.foreign-source");
  expect(captured).toEqual([2n]);
});

test("browser drops a bound drained fence before causal decoding", async () => {
  const sent: Uint8Array[] = [];
  const session = { documentBinding: { port: { uri: "actor://document", send: (_uri: string, bytes: Uint8Array) => { sent.push(bytes); return true; } } }, documentBackboneReady: true, localEffectTail: Promise.resolve(), localEffectFailure: null };
  const effects = new ReservationTurnEffects({ session } as never);
  const make = (uri: string, payload: number[]) => ({ status: { tag: "idle" }, effects: [{ tag: "send-message", val: { target: { tag: "backbone", val: uri }, payload: Uint8Array.from(payload), origin: { operation: 18446744073709551615n, admissionGeneration: 2n, disposition: "drained" } } }] });
  expect((await effects.routeTurnEffects(make("actor://document", []), "ordinary")).mutations).toBe(0);
  expect((await effects.routeTurnEffects(make("actor://document", []), "control")).controlOutbound).toEqual([]);
  expect(sent).toEqual([]);
  await expect(effects.routeTurnEffects(make("actor://foreign", []), "ordinary")).rejects.toThrow("invalid-fence");
  await expect(effects.routeTurnEffects(make("actor://document", [1]), "ordinary")).rejects.toThrow("invalid-fence");
  const malformed = make("actor://document", []);
  malformed.effects[0]!.val.origin.operation = 9 as never;
  await expect(effects.routeTurnEffects(malformed, "ordinary")).rejects.toThrow("invalid backbone origin");
  const part = new Uint8Array(43); part.set([0x80, 0, 0x47, 1]); new DataView(part.buffer).setUint32(36, 1, true); part[42] = 7;
  const wire = encodeBackboneMessage({ kind: "mutations", envelopes: part });
  const authored = make("actor://document", Array.from(wire));
  authored.effects[0]!.val.origin.disposition = "message";
  expect((await effects.routeTurnEffects(authored, "ordinary")).mutations).toBe(0);
  expect(sent).toEqual([wire]);
});

test("an acknowledged Draw terminal follows only its own artifact receipt across a generation change", async () => {
  const child = {}, registry = new OperationCompletionRegistry();
  const session = { child, operationCompletions: registry, localEffectTail: Promise.resolve(), localEffectFailure: null };
  const effects = new ReservationTurnEffects({ session } as never);
  const owner = { scope: { spaceId: "s", documentId: "d" }, verifiedSurfaceId: "v", appChannelVersion: BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION, activationGeneration: "2", instanceId: 0, surfaceRevision: 3, actionSequence: 7 } as const;
  const born = { ...started, generation: frontier.start };
  const source = { child: child as never, assertCurrent: () => {} };
  const page = (lane: number, generation: string, sequence: number, body = "", receiver = 0, operation = born.operationId) => {
    const header = Buffer.alloc(30), bytes = Buffer.from(body);
    header.writeUInt32LE(receiver, 0);
    header.writeBigUInt64LE(BigInt(operation), 4);
    header.writeBigUInt64LE(BigInt(generation), 12);
    header.writeUInt32LE(sequence, 20);
    header[24] = 1;
    header[25] = lane;
    header.writeUInt32LE(bytes.length, 26);
    return Buffer.concat([Buffer.from("semio.typed-operation-page.v1\0"), header, bytes]);
  };
  const reply = { ...owner, kind: "browser-actor-action-result", outcome: "guest-applied", started: born } as const;
  const receipt = `{"generationBefore":${frontier.start},"generationAfter":${frontier.end}}`;
  const proof = page(frontier.artifactLane, frontier.end, frontier.pageSequence, receipt);
  const terminal = page(TYPED_OPERATION_LANE_TERMINAL, frontier.end, frontier.terminalSequence);
  const route = (value: Uint8Array, hold = source) => effects.routeTurnEffects(turn(value), "ordinary", undefined, hold);
  await effects.routeTurnEffects(turn(frame(7, born, `operation:${born.operationId}:${born.generation}`)), { ...publication(), owner: owner as never }, undefined, source);
  expect(registry.markPosted(child, reply as never)).toBeUndefined();
  const absent = async () => {
    const routed = await route(terminal);
    expect(registry.confirm(child, routed.acknowledgements[0] as object)).toBeUndefined();
  };
  await absent();
  await route(proof, { ...source, child: {} as never });
  await route(page(frontier.artifactLane, frontier.end, frontier.pageSequence, receipt, 0, "4"));
  await route(page(frontier.artifactLane, frontier.end, frontier.pageSequence, `{"generationBefore":${frontier.other},"generationAfter":${frontier.end}}`));
  await absent();
  const accepted = await route(proof);
  await absent();
  expect(registry.confirm({}, accepted.acknowledgements[0] as object)).toBeUndefined();
  await absent();
  expect(registry.confirm(child, accepted.acknowledgements[0] as object)).toBeUndefined();
  await route(proof);
  for (const [generation, sequence] of [[frontier.start, frontier.terminalSequence], [frontier.end, frontier.pageSequence]] as const) {
    const stale = await route(page(TYPED_OPERATION_LANE_TERMINAL, generation, sequence));
    expect(registry.confirm(child, stale.acknowledgements[0] as object)).toBeUndefined();
  }
  const exact = await route(terminal);
  expect(registry.confirm(child, exact.acknowledgements[0] as object)).toEqual({
    ...owner, kind: "browser-actor-operation-completion", started: born, artifactPublished: true,
  });
  expect(registry.confirm(child, exact.acknowledgements[0] as object)).toBeUndefined();

  const native = new OperationCompletionRegistry(), emitted: unknown[] = [];
  native.started(child, owner, born);
  native.markPosted(child, reply as never);
  const owning = { ...session, lifetime: {}, operationCompletions: native, postOperationCompletion: (_child: object, event: unknown) => {
    if (event !== undefined) emitted.push(event);
  } };
  const hostEffects = new ReservationTurnEffects({ session: owning } as never);
  let acknowledged = 0;
  const patches = new ReservationUiPatches({
    session: owning, effects: hostEffects, lanes: {
      driveSpawnedJobs: async () => [],
      invokePoll: async (_child: object, requests: unknown[]) => {
        expect(requests).toHaveLength(1);
        expect(emitted).toEqual([]);
        return ++acknowledged === 1 ? turn(terminal) : turn();
      },
    },
  } as never);
  patches.captureUiPatch = () => null;
  await expect(patches.reconcileUiPatches(turn(proof), child as never, () => {})).resolves.toMatchObject({ moreWork: false });
  expect(acknowledged).toBe(2);
  expect(emitted).toEqual([{ ...owner, kind: "browser-actor-operation-completion", started: born, artifactPublished: true }]);
});
