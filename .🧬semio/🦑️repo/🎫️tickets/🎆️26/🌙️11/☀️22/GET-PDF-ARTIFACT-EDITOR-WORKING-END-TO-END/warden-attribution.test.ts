import { expect, test } from "bun:test";
import { pathToFileURL } from "node:url";
import { join } from "node:path";
const base = "🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity";
const { classifyWardenSubjectsV1 } = await import(pathToFileURL(join(process.cwd(), base, "🛡️warden/🟦️.ts")).href);
const { treeMegabytesV1 } = await import(pathToFileURL(join(process.cwd(), base, "📡️sampling/🟦️.ts")).href);
const row = (pid: number, parent: number, mb: number, command: string) => ({ pid, parent, group: pid, memoryKilobytes: mb * 1024, rssKilobytes: mb * 1024, stopped: false, elapsedSeconds: 30, start: `start-${pid}`, command });
const rows = [row(10, 1, 100, "root script"), row(11, 10, 20, "cargo"), row(12, 11, 9000, "rustc"), row(13, 12, 200, "linker")];
const tables = { roots: ["root"], never: [], kinds: [
  { name: "script", rank: 1, pattern: "script", actions: ["cancel"], signal: "SIGTERM", scope: "tree", capMegabytes: 1000 },
  { name: "compiler", rank: 2, pattern: "rustc", actions: ["cancel"], signal: "SIGTERM", scope: "tree", capMegabytes: 10000 },
] };
test("partitioned owned footprint excludes separately classified compiler subtree", () => {
  const subjects = classifyWardenSubjectsV1(rows, tables);
  expect(subjects.map((subject: any) => [subject.pid, subject.megabytes])).toEqual([[10, 120], [12, 9200]]);
  expect(treeMegabytesV1(rows, 10)).toBe(9320);
  expect(treeMegabytesV1(rows, 10, { attached: [], excluded: new Set([12]) })).toBe(120);
  expect(treeMegabytesV1(rows, 12, { attached: [], excluded: new Set() })).toBe(9200);
});

test("the live warden must not cap a parent for a separately owned compiler", async () => {
  const { runHostWardenLoopV1 } = await import(pathToFileURL(process.env.WARDEN_TEST_LOOP ?? join(process.cwd(), base, "🛡️warden/🔁️loop/🟦️.ts")).href);
  const { HOST_WARDEN_POLICY_V1 } = await import(pathToFileURL(join(process.cwd(), base, "🛡️warden/🟦️.ts")).href);
  const { TEST_WARDEN_INPUT_V1 } = await import(pathToFileURL(join(process.cwd(), base, "🛡️warden/🧪️tests/🎛️policy/🟦️.ts")).href);
  const { mkdtempSync, rmSync, mkdirSync } = await import("node:fs");
  const dir = join(import.meta.dir, "🗑️generated"); mkdirSync(dir, { recursive: true });
  const temp = mkdtempSync(join(dir, "warden-proof-"));
  const signals: string[] = [];
  try {
    await runHostWardenLoopV1({ ...TEST_WARDEN_INPUT_V1, tables, workspaces: [], platform: "linux", maxTicks: 1, code: "fixture", policy: { ...HOST_WARDEN_POLICY_V1, capMilliseconds: 0 }, grants: () => [], waiters: () => [], ports: {
      directory: temp, now: Date.now, mode: () => "enforce", write: () => {}, sleep: async () => {}, signal: (pid: number, name: string) => signals.push(`${name}:${pid}`),
      sample: async () => ({ totalMegabytes: 16384, availableMegabytes: 9000, swapUsedMegabytes: 0, swapOutMegabytesPerSecond: 0, compressedMegabytes: 0, pressure: "normal", swapFreeMegabytes: null, swapVolumeFreeMegabytes: null }),
      table: async () => rows, footprint: async (pid: number, scope?: { excluded: ReadonlySet<number> }) => treeMegabytesV1(rows, pid, scope ? { attached: [], excluded: scope.excluded } : undefined),
    }});
    expect(signals).toEqual([]);
  } finally { rmSync(temp, { recursive: true, force: true }); }
});

async function scenario(opts: { parent?: number; stale?: boolean; change?: boolean }) {
  const { runHostWardenLoopV1 } = await import(pathToFileURL(process.env.WARDEN_TEST_LOOP ?? join(process.cwd(), base, "🛡️warden/🔁️loop/🟦️.ts")).href);
  const { HOST_WARDEN_POLICY_V1 } = await import(pathToFileURL(join(process.cwd(), base, "🛡️warden/🟦️.ts")).href);
  const { TEST_WARDEN_INPUT_V1 } = await import(pathToFileURL(join(process.cwd(), base, "🛡️warden/🧪️tests/🎛️policy/🟦️.ts")).href);
  const { mkdtempSync, rmSync, mkdirSync } = await import("node:fs");
  const dir = join(import.meta.dir, "🗑️generated"); mkdirSync(dir, { recursive: true });
  const temp = mkdtempSync(join(dir, "warden-scenario-")), signals: string[] = [], probes: string[] = [];
  let tick = 0, reads = 0;
  try {
    await runHostWardenLoopV1({ ...TEST_WARDEN_INPUT_V1, tables, workspaces: [], platform: "linux", maxTicks: opts.change ? 2 : 1, code: "fixture", policy: { ...HOST_WARDEN_POLICY_V1, capMilliseconds: 60000 }, grants: () => [], waiters: () => [], ports: {
      directory: temp, now: Date.now, mode: () => "enforce", write: () => {}, sleep: async () => { tick++; }, signal: (pid: number, name: string) => signals.push(`${name}:${pid}`),
      sample: async () => ({ totalMegabytes: 16384, availableMegabytes: 9000, swapUsedMegabytes: 0, swapOutMegabytesPerSecond: 0, compressedMegabytes: 0, pressure: "normal", swapFreeMegabytes: null, swapVolumeFreeMegabytes: null }),
      table: async () => { reads++; return rows.map(item => item.pid === 12 && opts.stale && reads > 1 ? { ...item, start: "reused" } : item.pid === 10 ? { ...item, memoryKilobytes: (opts.parent ?? 100) * 1024 } : item.pid === 12 && opts.change && tick === 0 ? { ...item, memoryKilobytes: 0, command: "helper" } : opts.change && tick === 0 && item.pid === 13 ? { ...item, memoryKilobytes: 0 } : item); },
      footprint: async (pid: number, scope?: { excluded: ReadonlySet<number> }) => { probes.push(`${pid}:${[...scope?.excluded ?? []].join(",")}`); return pid === 10 ? (opts.stale ? 5000 : (opts.parent ?? 100) + 20) : 9200; },
    }});
    return { signals, probes };
  } finally { rmSync(temp, { recursive: true, force: true }); }
}

test("an independently excessive parent is still capped", async () => {
  const result = await scenario({ parent: 1100 });
  expect(result.signals).toContain("SIGTERM:10");
  expect(result.probes).toContain("10:12");
});
test("a reused compiler pid is never excluded from a fresh measurement", async () => {
  const result = await scenario({ stale: true });
  expect(result.probes).toContain("10:12");
  expect(result.signals).toEqual([]);
});
test("a changed subject partition invalidates the cached parent footprint", async () => {
  const result = await scenario({ change: true });
  expect(result.probes.filter(probe => probe.startsWith("10:"))).toEqual(["10:", "10:12"]);
  expect(result.signals).toEqual([]);
});

test("Darwin footprint honors excluded roots without attaching another tree", async () => {
  const { observeTreeMegabytesV1 } = await import(pathToFileURL(join(process.cwd(), base, "📡️sampling/🟦️.ts")).href);
  const seen: number[] = [];
  const value = await observeTreeMegabytesV1(10, async () => rows.map(item => `${item.pid} ${item.parent} ${item.rssKilobytes}`).join("\n"), "darwin", undefined, undefined, "footprint", undefined, { attached: [], excluded: new Set([12]) }, { footprint: (pid: number) => { seen.push(pid); return (rows.find(row => row.pid === pid)?.rssKilobytes ?? 0) * 1024; } });
  expect(value).toBe(120);
  expect(seen.sort()).toEqual([10, 11]);
});

async function edgeScenario(kind: "reparent" | "starvation" | "null") {
  const { runHostWardenLoopV1 } = await import(pathToFileURL(process.env.WARDEN_TEST_LOOP ?? join(process.cwd(), base, "🛡️warden/🔁️loop/🟦️.ts")).href);
  const { HOST_WARDEN_POLICY_V1 } = await import(pathToFileURL(join(process.cwd(), base, "🛡️warden/🟦️.ts")).href);
  const { TEST_WARDEN_INPUT_V1 } = await import(pathToFileURL(join(process.cwd(), base, "🛡️warden/🧪️tests/🎛️policy/🟦️.ts")).href);
  const { mkdtempSync, rmSync, mkdirSync, readFileSync } = await import("node:fs");
  const dir = join(import.meta.dir, "🗑️generated"); mkdirSync(dir, { recursive: true });
  const temp = mkdtempSync(join(dir, "warden-edge-")), signals: string[] = [], probes: string[] = [];
  let tick = 0, reads = 0;
  const edgeTables = { ...tables, kinds: tables.kinds.map(item => ({ ...item, capMegabytes: 1000 })) };
  try {
    await runHostWardenLoopV1({ ...TEST_WARDEN_INPUT_V1, tables: edgeTables, workspaces: [], platform: "linux", maxTicks: kind === "reparent" ? 1 : 3, code: "fixture", policy: { ...HOST_WARDEN_POLICY_V1, capMilliseconds: 0, capProbeMaximum: kind === "starvation" ? 1 : 8 }, grants: () => [], waiters: () => [], ports: {
      directory: temp, now: Date.now, mode: () => "enforce", write: () => {}, sleep: async () => { tick++; }, signal: (pid: number, name: string) => signals.push(`${name}:${pid}`),
      sample: async () => ({ totalMegabytes: 16384, availableMegabytes: 9000, swapUsedMegabytes: 0, swapOutMegabytesPerSecond: 0, compressedMegabytes: 0, pressure: "normal", swapFreeMegabytes: null, swapVolumeFreeMegabytes: null }),
      table: async () => { reads++; return [row(10, 1, 200, "root script"), row(11, 10, 20, "cargo"), row(12, 11, 100, "rustc"), row(14, kind === "reparent" && reads > 1 ? 12 : 10, 1, "unclassified")]; },
      footprint: async (pid: number, scope?: { excluded: ReadonlySet<number> }) => { probes.push(`${pid}:${[...scope?.excluded ?? []]}`); if (kind === "null" && pid === 10 && tick > 0) return null; return kind === "reparent" && pid === 10 ? 5000 : kind === "starvation" && pid === 12 ? 5000 : kind === "null" && pid === 10 ? 900 : 100; },
    }});
    return { signals, probes, state: JSON.parse(readFileSync(join(temp, HOST_WARDEN_POLICY_V1.stateFile), "utf8")) };
  } finally { rmSync(temp, { recursive: true, force: true }); }
}

test("reparented unclassified members invalidate a scoped snapshot", async () => {
  const result = await edgeScenario("reparent");
  expect(result.signals).toEqual([]);
});
test("a capped low-resident child eventually receives its own footprint probe", async () => {
  const result = await edgeScenario("starvation");
  expect(result.probes).toContain("12:");
  expect(result.signals).toContain("SIGTERM:12");
});
test("a null probe retains the last valid footprint when ownership is unchanged", async () => {
  const result = await edgeScenario("null");
  expect(result.probes.filter(probe => probe === "10:12").length).toBeGreaterThan(1);
  expect(result.state.subjects.byKind.script.megabytes).toBe(900);
});

test("complete charged rows partition around a later-added grant without a duplicate tree probe", async () => {
  const { runHostWardenLoopV1 } = await import(pathToFileURL(process.env.WARDEN_TEST_LOOP ?? join(process.cwd(), base, "🛡️warden/🔁️loop/🟦️.ts")).href);
  const { HOST_WARDEN_POLICY_V1 } = await import(pathToFileURL(join(process.cwd(), base, "🛡️warden/🟦️.ts")).href);
  const { TEST_WARDEN_INPUT_V1 } = await import(pathToFileURL(join(process.cwd(), base, "🛡️warden/🧪️tests/🎛️policy/🟦️.ts")).href);
  const { mkdtempSync, rmSync, mkdirSync, readFileSync } = await import("node:fs");
  const dir = join(import.meta.dir, "🗑️generated"); mkdirSync(dir, { recursive: true });
  const temp = mkdtempSync(join(dir, "warden-charge-")), probes: number[] = [];
  try {
    await runHostWardenLoopV1({ ...TEST_WARDEN_INPUT_V1, tables, workspaces: [], platform: "darwin", maxTicks: 1, code: "fixture", policy: { ...HOST_WARDEN_POLICY_V1, capMilliseconds: 0 }, grants: () => [{ id: "child-grant", pid: 11, reservedMegabytes: 1024 }], waiters: () => [], ports: {
      directory: temp, now: Date.now, mode: () => "observe", write: () => {}, sleep: async () => {}, signal: () => {},
      sample: async () => ({ totalMegabytes: 16384, availableMegabytes: 9000, swapUsedMegabytes: 0, swapOutMegabytesPerSecond: 0, compressedMegabytes: 0, pressure: "normal", swapFreeMegabytes: null, swapVolumeFreeMegabytes: null }),
      table: async () => rows.map(item => ({ ...item, nonresidentKilobytes: 0 })), footprint: async (pid: number) => { probes.push(pid); return 9999; },
    }});
    const state = JSON.parse(readFileSync(join(temp, HOST_WARDEN_POLICY_V1.stateFile), "utf8"));
    expect(state.subjects.byKind.script.megabytes).toBe(100);
    expect(state.grants.count).toBe(1);
    expect(state.subjects.byKind.compiler.megabytes).toBe(9200);
    expect(probes).toEqual([]);
  } finally { rmSync(temp, { recursive: true, force: true }); }
});
