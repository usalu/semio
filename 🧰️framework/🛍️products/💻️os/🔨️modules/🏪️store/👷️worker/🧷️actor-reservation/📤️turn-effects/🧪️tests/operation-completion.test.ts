import { expect, test } from "bun:test";
import { BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION, type BrowserActorActionResultV1 } from "@semio-tech/framework/browser-bundle/action-handoff";
import { OperationCompletionRegistry } from "../operation-completions.ts";
import { ActorMutationBarrierV1 } from "../../🛑️mutation-barrier/🟦️.ts";
import holdFixture from "./operation-hold.json";
import { ReservationUiPatches } from "../../🩹️ui-patch-reconciliation/🟦️.ts";

const owner = { scope: { spaceId: "s", documentId: "d" }, verifiedSurfaceId: "surface", appChannelVersion: BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION, activationGeneration: "2", instanceId: 0, surfaceRevision: 3, actionSequence: 4 } as const;
const started = { operationId: "17", generation: "5" };
const token = { receiver: 0, operation: 17n, generation: 5n, sequence: 3, attempt: 1 };
const reply: BrowserActorActionResultV1 = { ...owner, kind: "browser-actor-action-result", outcome: "guest-applied", started, mutationCount: 0, commit: null, hostEffects: [], historyPatches: [] };

test("completion waits for the exact child, page acknowledgement and posted action", () => {
  const registry = new OperationCompletionRegistry(), child = {}, ack = {};
  registry.started(child, owner, started);
  expect(registry.observe({}, token, ack)).toBe(false);
  expect(registry.observe(child, { ...token, generation: 6n }, ack)).toBe(false);
  expect(registry.observe(child, { ...token, receiver: 1 }, ack)).toBe(false);
  expect(registry.observe(child, token, ack, "failed")).toBe(true);
  expect(() => registry.observe(child, { ...token, attempt: 2 }, {}, "failed")).toThrow("operation-completion-conflicting-terminal");
  expect(registry.confirm(child, {})).toBeUndefined();
  expect(registry.confirm({}, ack)).toBeUndefined();
  expect(registry.markPosted(child, { ...reply, actionSequence: 9 })).toBeUndefined();
  expect(registry.markPosted(child, reply)).toBeUndefined();
  expect(registry.confirm(child, ack)).toEqual({ ...owner, kind: "browser-actor-operation-completion", started, fault: "failed" });
  expect(registry.confirm(child, ack)).toBeUndefined();
});

test("early acknowledgement is held until reply and retirement drops pending completion", () => {
  const registry = new OperationCompletionRegistry(), child = {}, ack = {};
  registry.started(child, owner, started);
  expect(registry.observe(child, token, ack)).toBe(true);
  expect(registry.confirm(child, ack)).toBeUndefined();
  expect(registry.markPosted(child, reply)).toEqual({ ...owner, kind: "browser-actor-operation-completion", started });
  registry.close();
  expect(registry.observe(child, token, {})).toBe(false);
});

test("worker publishes only after the actual acknowledgement poll succeeds", async () => {
  for (const fails of [true, false]) {
    const registry = new OperationCompletionRegistry(), child = {}, ack = { tag: "message", val: {} }, emitted: unknown[] = [];
    registry.started(child, owner, started);
    registry.observe(child, token, ack);
    registry.markPosted(child, reply);
    let first = true;
    const empty = { receipts: [], mutations: 0, publications: 0, refusals: [], hostEffects: [], historyPatches: [], jobs: [], controlOutbound: [] };
    const patches = new ReservationUiPatches({
      session: { lifetime: {}, operationCompletions: registry, postOperationCompletion: (_child: object, completion: unknown) => { if (completion !== undefined) emitted.push(completion); } },
      effects: { routeTurnEffects: async () => ({ ...empty, acknowledgements: first ? (first = false, [ack]) : [] }) },
      lanes: { driveSpawnedJobs: async () => [], invokePoll: async (_child: object, sent: unknown[]) => { expect(sent).toEqual([ack]); if (fails) throw Error("ack failed"); return { status: { tag: "idle" } }; } },
    } as never);
    patches.captureUiPatch = () => null;
    const result = patches.reconcileUiPatches({ status: { tag: "idle" } } as never, child as never, () => {});
    if (fails) await expect(result).rejects.toThrow("ack failed"); else await expect(result).resolves.toMatchObject({ moreWork: false });
    expect(emitted).toHaveLength(fails ? 0 : 1);
  }
});


test("started operation holds its actor until both exact reply and guest acknowledgement",async()=>{
 for(const order of holdFixture.orders){
  const ackFirst=order[0]==="guest-ack";
  const barrier=new ActorMutationBarrierV1(8),action=barrier.admit()!,childHold=action.hold(),registry=new OperationCompletionRegistry(),child={},ack={};
  registry.started(child,owner,started,childHold);const pause=barrier.pause()!,done=pause.wait(new AbortController().signal);let ready=false;void done.then(v=>{ready=v});action.finish(true);
  expect(registry.observe(child,token,ack)).toBe(true);
  if(ackFirst)registry.confirm(child,ack);else registry.markPosted(child,reply);
  await Promise.resolve();expect(ready).toBe(false);
  if(ackFirst)registry.markPosted(child,reply);else registry.confirm(child,ack);
  expect(await Promise.race([done,new Promise(resolve=>setTimeout(()=>resolve("pending"),100))])).toBe(true);pause.release();
 }
});
test("rejected start and registry retirement cannot certify the child hold",async()=>{
 for(const disposition of holdFixture.abortCases){
  const retired=disposition==="retired";
  const barrier=new ActorMutationBarrierV1(8),action=barrier.admit()!,childHold=action.hold(),registry=new OperationCompletionRegistry(),child={};registry.started(child,owner,started,childHold);action.finish(true);const pause=barrier.pause()!;
  if(retired)registry.close();else registry.markPosted(child,{...reply,outcome:"rejected",started:undefined});
  expect(await Promise.race([pause.wait(new AbortController().signal),new Promise(resolve=>setTimeout(()=>resolve("pending"),100))])).toBe(false);pause.release();
 }
});

test("unobserved operations drain internally without emitting renderer completion",async()=>{
 for(const order of holdFixture.orders){const barrier=new ActorMutationBarrierV1(8),root=barrier.admit()!,childHold=root.hold(),registry=new OperationCompletionRegistry(),child={},ack={};registry.started(child,owner,started,childHold,false);root.finish(true);const pause=barrier.pause()!,wait=pause.wait(new AbortController().signal);let ready=false;void wait.then(v=>{ready=v});expect(registry.observe(child,token,ack,"original fault")).toBe(false);if(order[0]==="guest-ack")expect(registry.confirm(child,ack)).toBeUndefined();else expect(registry.markPosted(child,reply)).toBeUndefined();await Promise.resolve();expect(ready).toBe(false);if(order[0]==="guest-ack")expect(registry.markPosted(child,reply)).toBeUndefined();else expect(registry.confirm(child,ack)).toBeUndefined();expect(await Promise.race([wait,new Promise(resolve=>setTimeout(()=>resolve("pending"),100))])).toBe(true);pause.release();}
});

test("document reads use the issued operation and are revoked when its terminal page is observed", () => {
  const registry = new OperationCompletionRegistry();
  const child = {};
  expect(registry.captureDocumentRead(child, token.operation, token.generation)).toBeUndefined();
  registry.started(child, owner, started);
  expect(registry.captureDocumentRead({}, token.operation, token.generation)).toBeUndefined();
  expect(registry.captureDocumentRead(child, token.operation, token.generation + 1n)).toBeUndefined();
  const held = registry.captureDocumentRead(child, token.operation, token.generation);
  expect(held?.owner).toEqual(owner);
  expect(held?.active()).toBe(true);
  expect(held?.signal.aborted).toBe(false);
  registry.observe(child, token, {});
  expect(held?.active()).toBe(false);
  expect(held?.signal.aborted).toBe(true);
  expect(registry.captureDocumentRead(child, token.operation, token.generation)).toBeUndefined();
});

test("rejected and retired operations cancel their current-document reads", () => {
  for (const retire of [false, true]) {
    const registry = new OperationCompletionRegistry();
    const child = {};
    registry.started(child, owner, started);
    const held = registry.captureDocumentRead(child, token.operation, token.generation);
    expect(held?.active()).toBe(true);
    if (retire) registry.close();
    else registry.markPosted(child, { ...reply, outcome: "rejected", started: undefined });
    expect(held?.signal.aborted).toBe(true);
    expect(held?.active()).toBe(false);
  }
});
