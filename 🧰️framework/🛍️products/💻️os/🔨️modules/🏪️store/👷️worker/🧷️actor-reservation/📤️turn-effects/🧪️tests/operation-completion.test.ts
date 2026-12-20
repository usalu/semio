import { expect, test } from "bun:test";
import { BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION, type BrowserActorActionResultV1 } from "@semio-tech/framework/browser-bundle/action-handoff";
import { OperationCompletionRegistry } from "../operation-completions.ts";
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
