import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { encodePackValue } from "@semio-tech/framework/packs";
import { encodeAppFrame } from "@semio-tech/framework/app-channel";
import { FRAMEWORK_RESERVED_JOB_KIND } from "@semio-tech/framework";
import { createSpawnedJobDriver } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/🟦️.ts";
import { createUnsolicitedHostEffectsV1, pendingCompletionEffects, pendingTurnEffects } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🏁️operation-completion/🟦️.ts";
import cases from "./wfc-background-effects.json" with { type: "json" };

for (const [index, row] of cases.entries()) {
  test(row.source + " routes its dispatch effect once to its owner", async () => {
    const id = 92400 + index, actor = "wfc-background-effects-" + id;
    const unsolicitedHostEffects = createUnsolicitedHostEffectsV1();
    const errors: unknown[] = [];
    const frames: Uint8Array[] = [];
    const scope = {
      pluginId: "wfc", state: { disposing: false }, documentBindings: new Map(), closingInstances: new Set(), actorIdByInstance: new Map([[id, actor]]),
      turnOutcomes: { push: (outcome: { error?: unknown; frames?: Uint8Array[] }) => { if (outcome.error) errors.push(outcome.error); frames.push(...(outcome.frames ?? [])); } },
      shardClient: { captureActorActivation: () => ({ assertActive() {} }), startJob: async () => {}, stepJob: async () => ({ status: "done", value: Uint8Array.of() }) },
      unsolicitedHostEffects,
    };
    const seen: unknown[] = [];
    unsolicitedHostEffects.subscribe(id, effects => { seen.push(...effects); return true; });
    const args = { payloadJson: JSON.stringify({ done: true, assignments: { origin: "tile" } }) };
    const effect = { tag: "dispatch-action", val: { req: 2, params: { action: row.action, args: encodePackValue(args), delayMs: 0 } } };
    const completed = row.source === "typed-completion";
    const frame = encodeAppFrame({ OperationCompleted: { operation: 1n, revision: 3n, ui_scope: [], history_patch: [] } });
    const output = completed ? [effect, { tag: "send-message", val: { target: { tag: "shell", val: String(id) }, payload: Array.from(frame) } }] : [effect];
    const events: unknown[] = [];
    const instances = { requireActorId: () => actor, submitTurn: async (_: string, incoming: unknown[]) => {
      events.push(...incoming);
      return { effects: incoming.length > 0 ? output : [], uiPatches: [], nextWake: null, status: "idle" };
    } };
    const ui = { acceptUiPatches: async () => ({ acknowledgements: [], turns: [] }) };
    const driver = createSpawnedJobDriver(scope as never, instances as never, ui as never, { drainTypedOperations: async () => {} });
    const kind = row.source.includes("reserved-job") ? FRAMEWORK_RESERVED_JOB_KIND : "semio.wfc.fixture";
    const spawn = { tag: "spawn-job", val: { job: 1n, kind, input: Uint8Array.of() } };
    try {
      if (row.source === "timer") await driver.deliverTimer(id, actor, scope.shardClient.captureActorActivation() as never, 1n);
      else if (row.invocation) await driver.commitReservedToolSpawnsWhileSerialized(id, actor, [spawn], undefined);
      else if (row.source === "detached-reserved-job") {
        expect(driver.routeHostEffects(id, [spawn], undefined)).toEqual([]);
        await driver.flushReservedJobDrives();
      } else {
        const terminal = Promise.withResolvers<void>();
        const dispose = driver.subscribeSpawnedJobProgress(id, terminal.resolve);
        try {
          expect(driver.routeHostEffects(id, [spawn], undefined)).toEqual([]);
          await terminal.promise;
        } finally { dispose(); }
      }
      expect(events).toHaveLength(1);
      expect(errors).toEqual([]);
      const expected = row.unsolicited ? [{ dispatchAction: { req: 2, action: row.action, args, delayMs: 0 } }] : [];
      expect(seen, JSON.stringify({ pending: pendingTurnEffects.get(id), source: row.source })).toEqual(expected);
      expect(pendingTurnEffects.get(id) ?? []).toEqual(row.reply ? [effect] : []);
      expect(pendingCompletionEffects.get(id) ?? []).toEqual(completed ? [effect] : []);
      expect(frames).toEqual(completed ? [frame] : []);
      using db = new Database(":memory:");
      const oracle = db.query<{ unsolicited: number; reply: number; completion: number }, [number, number]>("select (?1 = 0 and ?2 = 0) as unsolicited, (?1 = 1 and ?2 = 0) as reply, ?2 as completion");
      expect(oracle.get(Number(row.invocation), Number(completed))).toEqual({ unsolicited: row.unsolicited, reply: row.reply, completion: Number(completed) });
    } finally { pendingTurnEffects.delete(id); pendingCompletionEffects.delete(id); unsolicitedHostEffects.retire(id); }
  }, 3000);
}
