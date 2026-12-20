import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { join } from "node:path";
import { mkdtemp, mkdir, readFile, rm, writeFile } from "node:fs/promises";
import cases from "./journey-portable-cases.json";
import { planJourneys } from "./run-all-journeys.ts";

test("suite arguments and inherited filter follow the independent fixture", () => {
  const oracle = new Database(":memory:");
  try {
    const admission = oracle.query<{ reserve: number }, [number | null]>("SELECT ?1 IS NULL AS reserve");
    for (const row of cases) {
      const inherited = row.planCpu === null ? {} : { SEMIO_HOST_CAPACITY_PLAN: JSON.stringify({
        version: 1, id: "abcdef0123456789abcdef0123456789", jobs: 1, cpu: row.planCpu, memoryMegabytes: 3840, fixedMegabytes: 0, floorMegabytes: 3276,
      }) };
      const plan = planJourneys(row.args, { ...inherited, SEMIO_REPO_BINARY: row.repoBinary, STEPS: "focused", LANGS: "en de", JOURNEY_MEMORY: "1234", HISTORY_MEMORY: "5678" }, "/ticket", "/output", "/managed/bun", row.planCpu !== null);
      expect(plan.map(run => run.name)).toEqual(row.names);
      const reserve = admission.get(row.planCpu)?.reserve;
      for (const run of plan) {
        expect(run.env.STEPS ?? null).toBe(row.steps);
        expect(run.env.JOURNEY).toBe(run.name);
        expect(run.env.JOURNEY_ARTIFACTS).toBe(join("/output", run.name));
        const journey = ["/managed/bun", join("/ticket", run.name === "journey" ? "sourcing-journey.ts" : `journey-${run.name}.ts`), "en", "de"];
        expect(run.command).toEqual(reserve
          ? [row.repoBinary ?? "repo", "capacity", "run", `--memory=${run.name === "history" ? "5678" : "1234"}`, `--cpu=${row.expectedCpu}`, "--", ...journey]
          : journey);
        expect(run.env.SEMIO_HOST_CAPACITY_PLAN).toBe(inherited.SEMIO_HOST_CAPACITY_PLAN);
      }
    }
  } finally { oracle.close(); }
});

test("an environment plan alone leaves the journey on managed admission", () => {
  const SEMIO_HOST_CAPACITY_PLAN = JSON.stringify({
    version: 1, id: "00000000000000000000000000000000", jobs: 1, cpu: 1, memoryMegabytes: 3840, fixedMegabytes: 0, floorMegabytes: 3276,
  });
  const [{ command }] = planJourneys(["history"], { SEMIO_HOST_CAPACITY_PLAN }, "/ticket", "/output", "/managed/bun");
  expect(command.slice(0, 5)).toEqual(["repo", "capacity", "run", "--memory=4096", "--cpu=2"]);
});

test("entry rejects partial strict runs, existing summaries, and unknown suites", async () => {
  const generated = join(import.meta.dir, "🗑️generated");
  await mkdir(generated, { recursive: true });
  const out = await mkdtemp(join(generated, "portable-test-"));
  const entry = join(import.meta.dir, "run-all-journeys.ts");
  const invoke = async (args: string[], env: Record<string, string>) => {
    const child = Bun.spawn([process.execPath, entry, ...args], { cwd: out, env: { ...process.env, SOURCING_ACTIVATION_ACTION: "", JOURNEY_OUTPUT: out, ...env }, stdout: "pipe", stderr: "pipe" });
    const [status, stderr] = await Promise.all([child.exited, new Response(child.stderr).text()]);
    return { status, stderr };
  };
  try {
    expect(await invoke(["editing"], { SOURCING_ACTIVATION_ACTION: "launch", LANGS: "en de" })).toMatchObject({ status: 2, stderr: expect.stringContaining("Strict acceptance requires") });
    await writeFile(join(out, "summary.txt"), "previous\n");
    expect((await invoke([], { SOURCING_ACTIVATION_ACTION: "refresh", LANGS: "en de" })).status).toBe(1);
    expect(await readFile(join(out, "summary.txt"), "utf8")).toBe("previous\n");
    expect(await invoke(["unknown"], {})).toMatchObject({ status: 2, stderr: expect.stringContaining("Unknown sourcing journey unknown") });
    expect(await readFile(join(out, "summary.txt"), "utf8")).toBe("");
  } finally { await rm(out, { recursive: true, force: true }); }
});
