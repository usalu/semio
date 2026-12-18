import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import * as api from "../../🟦️.ts";
import fixture from "./service.json" with { type: "json" };

test("the service capacity port follows issued descendants and waits for admission", async () => {
  const events: string[] = [], refused: string[] = [];
  const pending = Promise.withResolvers<Readonly<Record<string, string>>>();
  const port = {
    serve: async () => { events.push("serve"); return true; },
    rebuild: async (signal?: AbortSignal) => { signal?.throwIfAborted(); events.push("rebuild"); return true; },
  };
  const envelope = api.createScriptProcessEnvelope({ version: 1, owner: "fixture:service-capacity", maximumElapsedMilliseconds: 0 }, {}, Date.now());
  await api.withScriptProcessEnvelope(envelope, async original => {
    if (!api.scriptInvocationServiceCapacityV1(original)) refused.push("outside");
    let serving: api.ScriptServiceCapacityV1 | undefined;
    await api.withScriptInvocationCapacityV1(original, {}, async () => {
      await api.withScriptInvocationSignalV1(original, new AbortController().signal, async descendant => {
        const capacity = api.scriptInvocationServiceCapacityV1(descendant)!;
        const admitted = capacity.serve();
        const stop = new AbortController(), reason = Error("cancelled rebooking");
        const queued = capacity.rebuild(stop.signal);
        stop.abort(reason);
        await expect(queued).rejects.toBe(reason);
        refused.push("cancelled");
        await Promise.resolve();
        expect(events).toEqual([]);
        pending.resolve({});
        expect(await admitted).toBe(true);
        expect(await capacity.rebuild()).toBe(true);
        await expect(Promise.resolve().then(() => api.scriptInvocationServiceCapacityV1({ ...descendant }))).rejects.toThrow("Live Original process issuance required");
      });
      serving = api.scriptInvocationServiceCapacityV1(original);
    }, pending.promise, port);
    await expect(serving!.serve()).rejects.toThrow("Live Script service capacity required");
    refused.push("retired");
  });
  using sqlite = new Database(":memory:");
  const oracle = sqlite.query("select json_group_array(value) events from json_each(?1)");
  expect(oracle.get(JSON.stringify(events))).toEqual({ events: JSON.stringify(fixture.expected) });
  expect(oracle.get(JSON.stringify(refused))).toEqual({ events: JSON.stringify(fixture.refused) });
});
