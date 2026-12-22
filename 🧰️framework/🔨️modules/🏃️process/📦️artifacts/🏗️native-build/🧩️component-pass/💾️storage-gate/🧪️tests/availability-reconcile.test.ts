/** ⚖️ The real gate reconciles only a bounded mounted-image observation. */
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { admitPassStorageV1, NativeBuildStorageShortfallV1 } from "../🟦️.ts";
import { createStorageAvailabilityV1 } from "../⚖️availability/🟦️.ts";

const GiB = 1024 ** 3;
test("the actual gate uses the observed host-capped correction and retains device bounds", async () => {
  let now = 0, root = 4 * GiB, host = 20 * GiB, device = "image", probes = 0;
  const observed = () => ({ rootBytes: root, hostBytes: host, device, mounted: true });
  const availability = createStorageAvailabilityV1({ platform: "darwin", now: () => now, observe: observed, probe: () => { probes++; return 16 * GiB; } });
  using db = new Database(":memory:");
  const gate = await admitPassStorageV1({ pass: "test", predictedBytes: 8 * GiB, measured: true, reserveBytes: 2 * GiB, headroom: availability.read, running: () => [], settled: () => [], reconcile: availability.reconcile, check: () => {}, log: () => {}, now: () => now, sleep: async () => {} });
  const reference = db.query("SELECT MIN(?1, ?2) >= ?3 + ?4 AS admitted").get(16 * GiB, host, 8 * GiB, 2 * GiB) as { admitted: number };
  expect(Number(gate.admitted)).toBe(reference.admitted);
  expect(probes).toBe(1);
  root = 2 * GiB; expect(availability.read()).toBe(14 * GiB);
  host = 9 * GiB; expect(availability.read()).toBe(9 * GiB);
  device = "different"; expect(availability.read()).toBe(root);
  device = "image"; now = 30001; expect(availability.read()).toBe(root);
  root = 0; host = 20 * GiB; availability.reconcile(); expect(availability.read()).toBe(0);
});

test("other platforms and unavailable container facts retain the physical reading", () => {
  const fact = { rootBytes: 4 * GiB, hostBytes: 20 * GiB, device: "volume", mounted: true };
  for (const [platform, result] of [["linux", 16 * GiB], ["darwin", undefined]] as const) {
    const availability = createStorageAvailabilityV1({ platform, now: () => 0, observe: () => fact, probe: () => result });
    availability.reconcile(); expect(availability.read()).toBe(fact.rootBytes);
  }
});

test("the component driver passes the real checked reconciliation port", () => {
  const source = readFileSync(new URL("../../🟦️.ts", import.meta.url), "utf8");
  expect(source).toContain("probe:()=>nativeImageContainerFreeBytesSyncV1(storageRoot)");
  expect(source).toContain("mountHeadroom(compilerMounts,passAvailability.read(),hostBytes())");
  expect(source).toContain("reconcile: () => { checkPassStart(); passAvailability.reconcile(); checkPassStart(); }");
});

test("a caller without reconciliation still refuses a real storage shortfall", async () => {
  let held = false;
  await expect(admitPassStorageV1({ pass: "test", predictedBytes: 8 * GiB, measured: true, reserveBytes: 2 * GiB, headroom: () => 4 * GiB, running: () => [], settled: () => [], hold: () => { held = true; }, check: () => {}, log: () => {}, now: () => 0, sleep: async () => {} })).rejects.toBeInstanceOf(NativeBuildStorageShortfallV1);
  expect(held).toBe(false);
});


test("reconciliation respects other mounts and cancellation", async () => {
  let probes = 0, held = false, cancelled = false;
  const availability = createStorageAvailabilityV1({ platform: "darwin", now: () => 0, observe: () => ({ rootBytes: 4 * GiB, hostBytes: 20 * GiB, device: "image", mounted: true }), probe: () => { probes++; return 16 * GiB; } });
  const base = { pass: "test", predictedBytes: 8 * GiB, measured: true, reserveBytes: 2 * GiB, headroom: () => Math.min(availability.read(), 9 * GiB), running: () => [], settled: () => [], reconcile: availability.reconcile, hold: () => { held = true; }, check: () => { if (cancelled) throw Error("cancelled"); }, log: () => {}, now: () => 0, sleep: async () => {} };
  await expect(admitPassStorageV1(base)).rejects.toBeInstanceOf(NativeBuildStorageShortfallV1);
  expect(probes).toBe(1); expect(held).toBe(false);
  cancelled = true;
  await expect(admitPassStorageV1({ ...base, headroom: () => 4 * GiB })).rejects.toThrow("cancelled");
  expect(probes).toBe(1); expect(held).toBe(false);
});

test("an admitted gate does not probe or reclaim", async () => {
  let probes = 0, reclaims = 0;
  await admitPassStorageV1({ pass: "test", predictedBytes: 8 * GiB, measured: true, reserveBytes: 2 * GiB, headroom: () => 10 * GiB, running: () => [], settled: () => [], reconcile: () => { probes++; }, reclaim: async () => { reclaims++; }, check: () => {}, log: () => {}, now: () => 0, sleep: async () => {} });
  expect(probes).toBe(0); expect(reclaims).toBe(0);
});


test("cancellation after reconciliation cannot admit a pass", async () => {
  let cancelled = false, held = false;
  await expect(admitPassStorageV1({ pass: "test", predictedBytes: 8 * GiB, measured: true, reserveBytes: 2 * GiB, headroom: () => cancelled ? 16 * GiB : 4 * GiB, running: () => [], settled: () => [], reconcile: () => { cancelled = true; }, hold: () => { held = true; }, check: () => { if (cancelled) throw Error("cancelled"); }, log: () => {}, now: () => 0, sleep: async () => {} })).rejects.toThrow("cancelled");
  expect(held).toBe(false);
});
