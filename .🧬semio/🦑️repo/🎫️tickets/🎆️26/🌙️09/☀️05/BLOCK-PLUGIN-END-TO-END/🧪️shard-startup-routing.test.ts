import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import fixture from "./🧫️shard-startup-routing.json" with { type: "json" };

const base = "🧰️framework/🔨️modules/🎭️actor/📮️shard-client";
async function candidate(relative: string) {
  const path = `${base}/${relative}/🟦️.ts`;
  const source = await readFile(path, "utf8");
  const patch = await readFile(new URL("./🩹️shard-startup-routing.patch", import.meta.url), "utf8");
  const section = patch.split(`--- a/${path}\n`)[1]?.split("--- a/")[0];
  if (!section) throw new Error(`missing patch for ${path}`);
  const original = source.split(/(?<=\n)/), output: string[] = [];
  let cursor = 0;
  const lines = section.split(/(?<=\n)/);
  for (let i = 1; i < lines.length;) {
    if (!lines[i]!.startsWith("@@ ")) { i++; continue; }
    const match = /^@@ -(\d+)(?:,\d+)? \+(\d+)(?:,\d+)? @@/.exec(lines[i++]!);
    if (!match) throw new Error("invalid patch hunk");
    const start = Number(match[1]) - 1;
    output.push(...original.slice(cursor, start)); cursor = start;
    while (i < lines.length && !lines[i]!.startsWith("@@ ")) {
      const line = lines[i++]!, sign = line[0], body = line.slice(1);
      if (!sign || !" +-".includes(sign)) continue;
      if (sign !== "+") { if (original[cursor] !== body) throw new Error(`source guard failed for ${path}`); cursor++; }
      if (sign !== "-") output.push(body);
    }
  }
  output.push(...original.slice(cursor));
  let text = output.join("");
  text = text.replace(/(from\s+["'])(\.{1,2}\/[^"']+)(["'])/g, (_all, left, specifier, right) => left + pathToFileURL(resolve(dirname(path), specifier)).href + right);
  const js = new Bun.Transpiler({ loader: "ts" }).transformSync(text);
  return import(`data:text/javascript;base64,${Buffer.from(js).toString("base64")}`);
}

test("real routing owner skips unavailable shards and retains round robin", async () => {
  const { ShardRouting } = await candidate("🧭️routing");
  for (const row of fixture.cases) {
    const shards = row.availability.map((available, index) => ({ index, available, actorIds: new Set<string>(), failure: available ? undefined : new Error(row.reason ?? "unavailable") }));
    const state = { shards, actorShard: new Map(), exclusiveIndices: new Set("exclusive" in row ? row.exclusive : []), nextRoundRobin: row.next };
    const owner = new ShardRouting({ state });
    for (const [at, expected] of row.assignments.entries()) expect(owner.assignShard(`actor-${at}`).index).toBe(expected);
    if (row.assignments.length === 0) {
      expect(() => owner.assignShard("actor")).toThrow(row.reason);
      expect(state.actorShard.size).toBe(0);
      expect(shards.every(slot => slot.actorIds.size === 0)).toBe(true);
    }
  }
});

test("real transport retains startup reason before admission and settles pending requests", async () => {
  const { ShardRouting } = await candidate("🧭️routing");
  const { ShardRequestTransport } = await candidate("📬️request-transport");
  let rejected: unknown, reported = "";
  const state: any = { shards: [], actorShard: new Map(), actorActivations: new Map(), exclusiveIndices: new Set(), nextRoundRobin: 0, pending: new Map(), now: () => 1, createWorker: () => ({ postMessage() {}, terminate() {} }), onActorTrap: (_: string, message: string) => { reported = message; } };
  const hub: any = { state, watchdog: { noteLiveness() {} }, effects: { abortOutstandingEffects() {} } };
  hub.routing = new ShardRouting(hub);
  const transport = new ShardRequestTransport(hub), slot = transport.spawnShard(0);
  state.shards.push(slot);
  slot.pendingRequestIds.add("request"); state.pending.set("request", { reject: (error: unknown) => { rejected = error; } });
  slot.worker.onmessage({ data: { kind: "trap", actorId: "*", activationGeneration: null, message: "worker startup requires JSPI" } });
  expect(reported).toBe("worker startup requires JSPI");
  expect(rejected).toBe(slot.failure);
  expect(state.pending.size).toBe(0);
  expect(() => hub.routing.assignShard("new")).toThrow("worker startup requires JSPI");
  slot.worker.onerror({ message: "redacted" });
  expect(() => hub.routing.assignShard("new")).toThrow("worker startup requires JSPI");
});

test("actor-specific traps keep their existing activation path", async () => {
  const { ShardRequestTransport } = await candidate("📬️request-transport");
  const events: string[] = [], activation = {};
  const state: any = { shards: [], now: () => 1, createWorker: () => ({ postMessage() {}, terminate() {} }), onActorTrap: (id: string) => events.push(`trap:${id}`), onActorDead: (id: string) => events.push(`dead:${id}`) };
  const hub: any = { state, watchdog: { noteLiveness() {} }, activations: { inboundActivation: () => activation, bury: () => events.push("bury") } };
  const transport = new ShardRequestTransport(hub), slot = transport.spawnShard(0);
  state.shards.push(slot);
  slot.worker.onmessage({ data: { kind: "trap", actorId: "actor", activationGeneration: 1n, message: "actor failure" } });
  expect(events).toEqual(["trap:actor", "bury", "dead:actor"]);
  expect(slot.available).toBe(true);
});
