import { expect, test } from "bun:test";
import vm from "node:vm";
import { shardWorkerSource } from "../../🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🟦️.ts";
import { classicShardWorkerSource, vmOriginalSource } from "../✂️worker-vm-source/🟦️.ts";

test("a turn that refuses one request is answered to its caller and never reported as a dead plugin", async () => {
  const posted: Record<string, unknown>[] = [];
  let dispatch: ((event: { data: Record<string, unknown> }) => Promise<void>) | undefined;
  let thrown: unknown;
  const context = vm.createContext({
    WebAssembly: { Suspending: class {}, promising: (value: unknown) => value },
    TextDecoder,
    console: { log: () => {}, error: () => {} },
    self: { postMessage: (message: Record<string, unknown>) => posted.push(message), addEventListener: (kind: string, callback: typeof dispatch) => { if (kind === "message") dispatch = callback; } },
    api: { originalSource: vmOriginalSource, poll: async () => { throw thrown; } },
  });
  new vm.Script(classicShardWorkerSource(shardWorkerSource())).runInContext(context);
  new vm.Script('actors.set("a", { api, activationGeneration: 1n, pendingAssets: [] });').runInContext(context);
  const fault = { code: "turn.demand-exceeds-turn", message: "refused", origin: "framework", severity: "error", scope: {}, retryable: true };
  for (const [index, refusedTurn] of [true, false].entries()) {
    posted.length = 0;
    thrown = Object.assign(new Error("original-turn.native-return-refused: authority (work-limit)"), refusedTurn ? { refusedTurn, fault } : {});
    await dispatch!({ data: { kind: "turn", requestId: `r${index}`, actorId: "a", activationGeneration: 1n, events: [], budget: {} } });
    const reply = posted.find((message) => message.kind === "result");
    expect([reply?.ok, posted.some((message) => message.kind === "worker-fault"), posted.some((message) => message.kind === "trap")]).toEqual([false, !refusedTurn, false]);
    if (refusedTurn) expect(reply?.fault).toEqual(fault);
  }
});
