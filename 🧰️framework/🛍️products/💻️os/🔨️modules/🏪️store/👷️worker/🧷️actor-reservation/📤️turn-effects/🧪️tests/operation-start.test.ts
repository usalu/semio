import { expect, test } from "bun:test";
import { encodeAppFrame, encodePackValue } from "../../../../../../🟦️";
import type { BrowserActorActionPublication } from "../../../🧩️actor-wire-helpers/🟦️.ts";
import { ReservationTurnEffects } from "../🟦️.ts";
import { OperationCompletionRegistry } from "../operation-completions.ts";
import { ActorMutationBarrierV1 } from "../../🛑️mutation-barrier/🟦️.ts";
import { TYPED_OPERATION_LANE_FAULT, TYPED_OPERATION_LANE_TERMINAL } from "@semio-tech/framework-actor/wire-turn/turn-result";

const started = { operationId: "18446744073709551615", generation: "2" };
const bytes = new Uint8Array();
const frame = (sequence: number, output: typeof started | null, invocationId: string) => encodeAppFrame({ Invocation: {
  in_reply_to: sequence, output: encodePackValue(output), diagnostics: bytes, ui_scope: bytes, history_patch: bytes, messages: bytes,
  mutations: encodePackValue([]), inverse_group: encodePackValue({ invocationId, mutations: [], inverseMutations: [] }),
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
  const owner = { scope: { spaceId: "s", documentId: "d" }, verifiedSurfaceId: "v", appChannelVersion: 1, activationGeneration: "2", instanceId: 0, surfaceRevision: 3, actionSequence: 7 } as const;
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
  const owner = { scope: { spaceId: "s", documentId: "d" }, verifiedSurfaceId: "v", appChannelVersion: 1, activationGeneration: "2", instanceId: 0, surfaceRevision: 3, actionSequence: 7 } as const;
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
 const owner={scope:{spaceId:"s",documentId:"d"},verifiedSurfaceId:"v",appChannelVersion:1,activationGeneration:"2",instanceId:0,surfaceRevision:3,actionSequence:7} as const;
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
 const owner={scope:{spaceId:"s",documentId:"d"},verifiedSurfaceId:"v",appChannelVersion:28,activationGeneration:"2",instanceId:0,surfaceRevision:3,actionSequence:7} as const;
 const body=Buffer.from('{"code":"draw-fault","message":"bad stroke"}'),header=Buffer.alloc(30);header.writeBigUInt64LE(BigInt(started.operationId),4);header.writeBigUInt64LE(BigInt(started.generation),12);header.writeUInt32LE(5,20);header[24]=1;header[25]=TYPED_OPERATION_LANE_FAULT;header.writeUInt32LE(body.length,26);
 const page=Buffer.concat([Buffer.from("semio.typed-operation-page.v1\0"),header,body]);const mode={...publication(),kind:"ui-intent" as const,accounting:root,accountingOwner:owner as never};const result=await effects.routeTurnEffects(turn(frame(7,started,`operation:${started.operationId}:${started.generation}`),page),mode,undefined,{child:child as never,assertCurrent:()=>{}});
 expect(result.refusals).toHaveLength(1);root.finish(true);const pause=barrier.pause()!,wait=pause.wait(new AbortController().signal);let ready=false;void wait.then(v=>{ready=v});expect(registry.confirm(child,result.acknowledgements[0] as object)).toBeUndefined();await Promise.resolve();expect(ready).toBe(false);expect(registry.markPosted(child,{...owner,kind:"browser-actor-action-result",outcome:"guest-applied",started} as never)).toBeUndefined();expect(await wait).toBe(true);pause.release();
});
