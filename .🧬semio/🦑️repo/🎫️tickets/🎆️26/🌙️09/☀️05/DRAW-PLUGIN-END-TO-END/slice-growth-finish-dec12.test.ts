import { expect, test } from "bun:test";
import { EventEmitter } from "node:events";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import scenarios from "./slice-growth-lifetime-dec12.json" with { type: "json" };

const source = resolve(
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs");
const staged = process.env.SLICE_POOL_STAGE;
let stageLoaded = false;
if (staged) {
  Bun.plugin({
    name: "staged-slice-pool",
    setup(build) {
      build.onLoad({ filter: /👷️slice-pool[\\/]🟨️\.mjs$/ }, ({ path }) => {
        expect(path).toBe(source);
        stageLoaded = true;
        return { contents: readFileSync(staged, "utf8"), loader: "js" };
      });
    },
  });
}
const { createSlicePoolV1 } = await import(source);
if (staged) expect(stageLoaded).toBe(true);

test.each(scenarios)("slice growth lifetime when $first comes first", async scenario => {
  const started = Promise.withResolvers<EventEmitter>();
  const pendingGrowth = Promise.withResolvers<AbortSignal>();
  const allowGrowth = Promise.withResolvers<number>();
  const released = Promise.withResolvers<void>();
  const events: string[] = [];
  let releases = 0;
  const pool = createSlicePoolV1({
    workerUrl: new URL("file:///unused"), maximum: 1, hostMegabytes: 8192,
    unlearnedMegabytes: 512, planLimitMegabytes: 1024, recycle: null, retention: null,
    sampleMilliseconds: 5, wardenHolds: () => false, wardenHold: () => undefined,
    pressure: () => ({ sample: () => ({ tripped: false }) }),
    reaper: { reap: async () => 0, killNow: () => undefined },
    claims: { claim: () => events.push("claim"), release: () => events.push("release") },
    growth: { maximum: 1, minimumMegabytes: 64, triggerBasisPoints: 10500,
      headroomBasisPoints: 12000, waitMilliseconds: 5000 },
    observe: () => 640,
    reserve: async () => ({
      megabytes: 512, attach: () => undefined,
      release: () => { releases++; released.resolve(); },
      grow: ({ signal }: { signal: AbortSignal }) => {
        pendingGrowth.resolve(signal);
        return allowGrowth.promise;
      },
    }),
    createWorker: () => {
      const child = Object.assign(new EventEmitter(), {
        pid: 43210, terminate: async () => undefined,
        suspend: () => undefined, resume: () => undefined,
      });
      started.resolve(child);
      return child;
    },
  });
  const hold = setTimeout(() => {}, 4000);
  const caller = new AbortController();
  try {
    const result = pool.run({ root: "/slice-growth-fixture" }, { signal: caller.signal });
    const worker = await started.promise;
    const growthSignal = await pendingGrowth.promise;
    if (scenario.first === "growth") {
      allowGrowth.resolve(256);
      await new Promise(resolve => setImmediate(resolve));
    }
    if (scenario.first === "cancel") {
      caller.abort(new Error("cancelled fixture"));
      await expect(result).rejects.toThrow("cancelled fixture");
    } else {
      worker.emit("message", { type: "done", graph: {} });
      await result;
    }
    await released.promise;
    allowGrowth.resolve(256);
    await new Promise(resolve => setImmediate(resolve));
    expect(growthSignal.aborted).toBe(scenario.growthAborted);
    expect(events).toEqual(scenario.claims);
    expect(releases).toBe(1);
  } finally {
    clearTimeout(hold);
    allowGrowth.resolve(0);
    await pool.close();
  }
}, 4500);
