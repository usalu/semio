/** 🤫️ Subject adapter of the quiet-forecast case: the real door re-enters under the quiet grant it holds, grows a quiet reservation whose tree outgrows it, and learns every outcome and the forecast that follows it.
 * @see ./🥒️.feature
 * @see ./🐍️.py
 * @see ../../🌡️host-capacity/🟦️.ts */
import { type AdapterContext, defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { mkdtempSync, readdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { forecastHostQuietV1, newHostCapacityIdV1, readHostCapacityPolicyV1, readHostCapacityStatusV1, readHostEstimateStoreV1, recordHostForecastV1, updateHostEstimateStoreV1, withHostCapacityV1, type HostEstimateStoreV1, type HostForecastV1, type HostSampleV1 } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import buildPolicy from "../../../🔣️policy.json" with { type: "json" };
import { buildCapacityAskV1, upgradeBuildCapacityV1, withBuildCapacityV1 } from "../../🟦️.ts";

const VECTORS = "shared://🤫️quiet/🔣️.json";

type Step = { readonly nowMs: number; readonly asked: boolean; readonly peakMegabytes: number };
type Vectors = {
  readonly leaf: string;
  readonly door: {
    readonly args: readonly string[];
    readonly quietRuns: readonly boolean[];
    readonly quietPeakMegabytes: number;
    readonly busyPeakMegabytes: number;
    readonly activeMilliseconds: number;
    readonly peakAtMilliseconds: number;
    readonly holdMegabytes: number;
    readonly reenteredPeakMegabytes: number;
    readonly quietObservedMegabytes: number;
    readonly outgrownObservedMegabytes: number;
    readonly queueFreeWithinMilliseconds: number;
    readonly growthLine: string;
    readonly language: string;
    readonly expect: { readonly quietReservedBelowMegabytes: number };
  };
  readonly sequences: readonly { readonly name: string; readonly store: HostEstimateStoreV1; readonly steps: readonly Step[]; readonly afterNowMs: number }[];
};

const policy = readHostCapacityPolicyV1({ ...buildPolicy.hostCapacity, wait: { ...buildPolicy.hostCapacity.wait, pollMilliseconds: 10, progressMilliseconds: 20, heartbeatMilliseconds: 20, sampleMaximumAgeMilliseconds: 0 } });
const strip = (args: readonly string[]) => args.filter((argument) => !argument.startsWith("--tool") && !argument.startsWith("--workers"));
const host = (): HostSampleV1 => ({ version: 1, atMs: Date.now(), platform: "darwin", cores: 10, totalMegabytes: 32768, availableMegabytes: 20000, pressure: "normal", swapUsedMegabytes: 0, swapOutMegabytesPerSecond: 0, load: 1, openFiles: 8000, openFilesMaximum: 245760, attachedImages: 10 });
const sample = async () => ({ host: host(), swappedOutMegabytes: 0 });
const control = () => ({ signal: new AbortController().signal, remainingMilliseconds: () => null, publish: async () => undefined, yieldContinuation: async () => undefined });
const ports = (directory: string, over: object = {}) => ({ directory, policy, strip, tool: "bazel", sample, observe: async () => 1100, write: () => undefined, exitCode: () => 0, ...over });

function vectors(ctx: AdapterContext): Vectors {
  return JSON.parse(new TextDecoder().decode(ctx.inputBytes(VECTORS))) as Vectors;
}

/** 🧹️ Runs a handler with a scratch directory factory and removes every directory it made. */
async function scoped<T>(body: (fresh: () => string) => Promise<T>): Promise<T> {
  const roots: string[] = [];
  try {
    return await body(() => {
      const root = mkdtempSync(join(tmpdir(), "q16d-"));
      roots.push(root);
      return root;
    });
  } finally {
    for (const root of roots) rmSync(root, { recursive: true, force: true });
  }
}

const leafOf = (door: Vectors["door"]) => buildCapacityAskV1(strip(door.args), {}, policy)!.lineage.at(-1)!;
const counts = (directory: string, leaf: string) => {
  const store = readHostEstimateStoreV1(directory);
  return { quiet: store.classes[`${leaf}~quiet`]?.samples.length ?? 0, busy: store.classes[`${leaf}~busy`]?.samples.length ?? 0 };
};
const seed = async (directory: string, leaf: string, door: Vectors["door"]) => {
  const base = Date.now() - 3_600_000;
  for (const [index, executed] of door.quietRuns.entries()) await updateHostEstimateStoreV1(directory, policy, (store) => recordHostForecastV1(policy, store, leaf, { executed, peakMegabytes: executed ? door.busyPeakMegabytes : door.quietPeakMegabytes, activeMilliseconds: door.activeMilliseconds, peakAtMilliseconds: door.peakAtMilliseconds, endedAtMs: base + index * 60_000 }));
};

/** 🚪️ The door re-enters under the quiet grant it holds beside a machine another run fills. */
async function reentry(ctx: AdapterContext): Promise<unknown> {
  const { door } = vectors(ctx), leaf = leafOf(door);
  return scoped(async (fresh) => {
    const directory = fresh(), lines: string[] = [];
    let release!: () => void;
    const hold = new Promise<void>((resolve) => { release = resolve; });
    const machine = withHostCapacityV1({ directory, policy, request: { id: newHostCapacityIdV1(), operation: "exec", priority: "batch", minimumJobs: 1, preferredJobs: 1, fixedMegabytes: door.holdMegabytes, perJobMegabytes: 0, cpuPerJob: 1 }, control: control(), environment: { LANG: "en_US.UTF-8" }, write: () => undefined, sample }, async () => hold);
    await seed(directory, leaf, door);
    await sleep(40);
    const environment: NodeJS.ProcessEnv = { SEMIO_HOST_CAPACITY_DIRECTORY: directory, LANG: "en_US.UTF-8" }, started = Date.now();
    let inner: { inherited: boolean; args: readonly string[]; ms: number; quiet: boolean | undefined } | undefined;
    const write = (line: string) => lines.push(line);
    await withBuildCapacityV1(door.args, environment, async (outer) => {
      await withBuildCapacityV1(door.args, environment, async (granted) => {
        const row = (await readHostCapacityStatusV1({ directory, policy, control: control(), sample })).grants.find((item) => item.id === outer.handle!.id)!;
        inner = { inherited: granted.handle!.inherited, args: granted.args, ms: Date.now() - started, quiet: row.quiet };
        await sleep(80);
      }, ports(directory, { observe: async () => door.reenteredPeakMegabytes, write }));
    }, ports(directory, { observe: async () => door.reenteredPeakMegabytes, write }));
    release();
    await machine;
    return {
      forecastQuiet: inner!.quiet === true,
      inherited: inner!.inherited,
      toolJobs: Number(inner!.args.at(-1)!.split("=")[1]),
      queueFree: inner!.ms < door.queueFreeWithinMilliseconds,
      growLines: lines.filter((line) => /grow|grown/u.test(line)).length,
      learned: counts(directory, leaf),
      grantsLeft: readdirSync(join(directory, "grants")).length,
    };
  });
}

/** 📈️ A quiet run whose tree outgrows its reservation grows without an executor asking. */
async function outgrowth(ctx: AdapterContext): Promise<unknown> {
  const { door } = vectors(ctx), leaf = leafOf(door);
  return scoped(async (fresh) => {
    const directory = fresh(), lines: string[] = [];
    let observed = door.quietObservedMegabytes, reserved = Infinity;
    await seed(directory, leaf, door);
    await withBuildCapacityV1(door.args, { SEMIO_HOST_CAPACITY_DIRECTORY: directory, LANG: door.language }, async (granted) => {
      reserved = granted.handle!.reservedMegabytes;
      await sleep(60);
      observed = door.outgrownObservedMegabytes;
      await sleep(400);
    }, ports(directory, { write: (line: string) => lines.push(line), observe: async () => observed }));
    return { quietReservationBelowCeiling: reserved < door.expect.quietReservedBelowMegabytes, growthLineInLanguage: lines.some((line) => new RegExp(door.growthLine, "u").test(line)), learned: counts(directory, leaf) };
  });
}

/** 🔁️ Every learned outcome and the forecast that follows it, replayed through the real door. */
async function replays(ctx: AdapterContext): Promise<unknown> {
  const document = vectors(ctx), leaf = document.leaf;
  const result: Record<string, unknown> = {};
  return scoped(async (fresh) => {
    for (const sequence of document.sequences) {
      const directory = fresh(), rows: unknown[] = [];
      await updateHostEstimateStoreV1(directory, policy, () => sequence.store);
      for (const step of sequence.steps) {
        const environment: NodeJS.ProcessEnv = { LANG: "en_US.UTF-8", SEMIO_HOST_CAPACITY_DIRECTORY: directory };
        const forecast = forecastHostQuietV1(policy, readHostEstimateStoreV1(directory), leaf, step.nowMs) as HostForecastV1;
        await withBuildCapacityV1(document.door.args, environment, async () => {
          if (step.asked) await upgradeBuildCapacityV1(undefined, environment);
          await sleep(70);
        }, ports(directory, { now: () => step.nowMs, observe: async () => step.peakMegabytes }));
        const store = readHostEstimateStoreV1(directory), learned = (suffix: string) => store.classes[`${leaf}~${suffix}`]?.samples.some((row) => row.atMs === step.nowMs) === true;
        rows.push({ forecast, executed: learned("busy") && !learned("quiet") });
      }
      result[sequence.name] = { steps: rows, after: forecastHostQuietV1(policy, readHostEstimateStoreV1(directory), leaf, sequence.afterNowMs) };
    }
    return result;
  });
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "reentered-door-keeps-the-quiet-grant": { subject: async (ctx) => ({ projection: await reentry(ctx) }) },
    "outgrown-quiet-reservation-learns-work": { subject: async (ctx) => ({ projection: await outgrowth(ctx) }) },
    "learned-outcomes-equal-the-numpy-model": { subject: async (ctx) => ({ projection: await replays(ctx) }) },
  },
});
