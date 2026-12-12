import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { setTimeout } from "node:timers/promises";
import fixture from "./idle-compaction-command-deadline.json" with { type: "json" };

const base = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc";
const idle = readFileSync(resolve(base, "🛌️idle/🟦️.ts"), "utf8");
const policy = idle.slice(idle.indexOf("export function planIdleCompactionV1"), idle.indexOf("/** 🪓️ What the retirement"));
const policyCode = new Bun.Transpiler({ loader: "ts" }).transformSync(policy)
  .replace("export function", "function").replace("export async function", "async function");
const compactOnIdleV1 = new Function(policyCode + ";return compactOnIdleV1;")();
const routing = await import(resolve("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts"));
const text = readFileSync(resolve(base, "⌨️command/🟦️.ts"), "utf8");
const position = text.indexOf("const results=await compactOnIdleV1");
const prefix = text.indexOf("reclaim:", position);
const suffix = text.indexOf("}}});", prefix);
if (position < 0 || prefix < 0 || suffix < 0) throw Error("Repository idle compaction callback not found");
const code = new Bun.Transpiler({ loader: "ts" }).transformSync(
  "const reclaim = " + text.slice(prefix + "reclaim:".length, suffix) + "\n    };",
);

test("the repository compaction child inherits the pass deadline", async () => {
  using db = new Database(":memory:");
  const oracle = db.query("select json_array(json_array('rust','failed'),json_array('dependencies','busy')) as rows");
  expect(JSON.parse(oracle.get().rows)).toEqual(fixture.verdicts);
  const envelope = routing.createScriptProcessEnvelope(
    { version: 1, owner: "test:idle-compaction", maximumElapsedMilliseconds: 5000 },
    { workspaceRoot: process.cwd() },
    Date.now(),
  );
  await routing.withScriptProcessEnvelope(envelope, async invocation => {
    const phaseControl = routing.createIssuedResourceControlV1(invocation, "test:idle-compaction", 0);
    const calls = [];
    const stamps = [];
    const route = new Function("maintenance", "routing", "invocation", "phaseControl", "rustBusy", code + ";return reclaim;");
    const reclaim = route({
      async reclaimImageIfQuiescentV1(actual, child, partition) {
        expect(actual).toBe(invocation);
        calls.push(partition);
        const didAbort = await Promise.race([
          new Promise(resolve => {
            if (child.signal.aborted) resolve(true);
            else child.signal.addEventListener("abort", () => resolve(true), { once: true });
          }),
          setTimeout(120, false),
        ]);
        if (didAbort) child.signal.throwIfAborted();
        return { outcome: "reclaimed", beforeBytes: 150, afterBytes: 50 };
      },
    }, routing, invocation, phaseControl, false);
    const result = await compactOnIdleV1({
      partitions: ["rust", "dependencies"],
      minimumIntervalMilliseconds: 0,
      maximumMilliseconds: 30,
      signal: invocation.control.signal,
      ports: {
        now: Date.now,
        due: () => true,
        lastAt: () => undefined,
        stamp: key => stamps.push(key),
        reclaim,
      },
    });
    expect(result.map(row => [row.partition, row.result])).toEqual(fixture.verdicts);
    expect(calls).toEqual(fixture.started);
    expect(stamps).toEqual(fixture.stamped);
    expect(phaseControl.signal.aborted).toBe(false);
  });
});
