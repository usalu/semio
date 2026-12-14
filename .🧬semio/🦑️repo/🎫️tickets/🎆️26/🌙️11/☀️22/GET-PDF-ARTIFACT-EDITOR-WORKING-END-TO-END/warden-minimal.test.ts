import { expect, test } from "bun:test";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { mkdirSync, mkdtempSync, readFileSync, rmSync } from "node:fs";

const base = "🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity";
const load = (path: string) => import(pathToFileURL(join(process.cwd(), base, path)).href);
const { HOST_WARDEN_POLICY_V1 } = await load("🛡️warden/🟦️.ts");
const { TEST_WARDEN_INPUT_V1 } = await load("🛡️warden/🧪️tests/🎛️policy/🟦️.ts");
const { runHostWardenLoopV1 } = await import(pathToFileURL(process.env.WARDEN_TEST_LOOP ?? join(process.cwd(), base, "🛡️warden/🔁️loop/🟦️.ts")).href);
const row = (pid: number, parent: number, mb: number, command: string, charged = true) => ({ pid, parent, group: pid, memoryKilobytes: mb * 1024, ...(charged ? { nonresidentKilobytes: 0 } : {}), stopped: false, elapsedSeconds: 30, start: `start-${pid}`, command });
const tables = { roots: ["root"], never: [], kinds: [
  { name: "script", rank: 1, pattern: "script", actions: ["cancel"], signal: "SIGTERM", scope: "tree", capMegabytes: 1000 },
  { name: "compiler", rank: 2, pattern: "rustc", actions: ["cancel"], signal: "SIGTERM", scope: "tree", capMegabytes: 10000 },
] };

async function run(rows: ReturnType<typeof row>[], grants: any[] = []) {
  const generated = join(import.meta.dir, "🗑️generated"); mkdirSync(generated, { recursive: true });
  const directory = mkdtempSync(join(generated, "warden-minimal-")), signals: string[] = [], probes: number[] = [];
  try {
    await runHostWardenLoopV1({ ...TEST_WARDEN_INPUT_V1, tables, workspaces: [], platform: "linux", maxTicks: 1, code: "fixture", policy: { ...HOST_WARDEN_POLICY_V1, capMilliseconds: 0 }, grants: () => grants, waiters: () => [], ports: {
      directory, now: Date.now, mode: () => "enforce", write: () => {}, sleep: async () => {}, signal: (pid: number, name: string) => signals.push(`${name}:${pid}`),
      sample: async () => ({ totalMegabytes: 16384, availableMegabytes: 9000, swapUsedMegabytes: 0, swapOutMegabytesPerSecond: 0, compressedMegabytes: 0, pressure: "normal", swapFreeMegabytes: null, swapVolumeFreeMegabytes: null }),
      table: async () => rows, footprint: async (pid: number) => { probes.push(pid); return pid === 10 ? rows.reduce((sum, item) => sum + item.memoryKilobytes, 0) / 1024 : 9200; },
    }});
    return { signals, probes, state: JSON.parse(readFileSync(join(directory, HOST_WARDEN_POLICY_V1.stateFile), "utf8")) };
  } finally { rmSync(directory, { recursive: true, force: true }); }
}

test("charged nested compiler does not inflate the parent cap", async () => {
  const result = await run([row(10, 1, 120, "root script"), row(12, 10, 9200, "rustc")]);
  expect(result.signals).toEqual([]);
  expect(result.probes).not.toContain(10);
  expect(result.state.subjects.byKind.script.megabytes).toBe(120);
});
test("a charged parent exceeding its own cap is still cancelled", async () => {
  const result = await run([row(10, 1, 1100, "root script"), row(12, 10, 200, "rustc")]);
  expect(result.signals).toContain("SIGTERM:10");
  expect(result.probes).not.toContain(10);
});
test("a non-nested classified subject keeps its tree probe", async () => {
  const result = await run([row(10, 1, 120, "root script"), row(11, 10, 20, "helper")]);
  expect(result.probes).toContain(10);
});
test("an incomplete charged tree keeps its tree probe", async () => {
  const result = await run([row(10, 1, 120, "root script"), row(12, 10, 9200, "rustc", false)]);
  expect(result.probes).toContain(10);
  expect(result.signals).toContain("SIGTERM:10");
});
test("a synthetic grant retains its aggregate tree measurement", async () => {
  const result = await run([row(10, 1, 100, "root script"), row(11, 10, 20, "helper"), row(12, 11, 200, "rustc")], [{ id: "child-grant", pid: 11, reservedMegabytes: 1024 }]);
  expect(result.state.subjects.byKind.granted.megabytes).toBe(220);
  expect(result.state.subjects.byKind.script.megabytes).toBe(120);
});
