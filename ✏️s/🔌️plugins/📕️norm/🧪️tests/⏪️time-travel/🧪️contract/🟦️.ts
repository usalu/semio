/** 🧾️ Validates the renderer-neutral norm engineering matrix against independent oracles before a browser is launched. */
import { expect, test } from "bun:test";
import { readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { runToolV1 } from "@semio-tech/process/tools/run";
import { semioSchemaAjvV1 } from "@semio-tech/framework/schema/oracles/validator";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import matrix from "../🧫️witness/🔣️.json" with { type: "json" };
import { timeTravelScenarioV1 } from "../🟦️.ts";

const playgrounds = JSON.parse(readFileSync(new URL("../../../../../🧑‍💻dev/🧩️catalog/🤖️generated/🚀️playgrounds.json", import.meta.url), "utf8")) as { variant: string; pluginId: string; ports: { react: number; wgpu: number } }[];
const scope = (path: string): string => {
  const [, collection, id] = /^([\w.]+)\[id=([^\]]+)\]/u.exec(path)!;
  return `scope:1:${collection.length}:${collection}${id.length}:${id}`;
};
const pinned = matrix.artifacts.filter(artifact => artifact.pin !== null);

test("engineering matrix is closed, bilingual and covers all fifteen norm artifacts under the independent schema oracle", () => {
  const validate = semioSchemaAjvV1({ strict: true, allErrors: true }).compile(schema);
  expect(validate(matrix), JSON.stringify(validate.errors)).toBe(true);
  expect(new Set(matrix.artifacts.map(artifact => artifact.variant)).size).toBe(15);
  expect(validate({ ...matrix, locales: ["en", "en"] })).toBe(false);
  expect(validate({ ...matrix, journey: ["boot", "edit", "reload"] })).toBe(false);
  expect(validate({ ...matrix, artifacts: matrix.artifacts.slice(1) })).toBe(false);
  expect(validate({ ...matrix, artifacts: [{ ...matrix.artifacts[0], pin: { field: {} } }, ...matrix.artifacts.slice(1)] })).toBe(false);
});

test("every matrix artifact is served on the port the generated playground catalog declares", () => {
  const norm = new Map(playgrounds.filter(playground => /^norm(-|$)/.test(playground.pluginId)).map(playground => [playground.variant, playground.ports]));
  expect(norm.size).toBe(15);
  for (const artifact of matrix.artifacts) expect(artifact.ports).toEqual(norm.get(artifact.variant)!);
});

test("each pinned witness changes the dependent utilization and preserves its owner", () => {
  expect(pinned.length).toBeGreaterThan(0);
  for (const { variant, pin } of pinned) {
    const witness = pin!;
    if (witness.linear) for (const state of Object.values(witness.states)) expect(state.value / witness.field.limit).toBeCloseTo(state.utilization!, 3);
    expect(witness.states.after.value).not.toBe(witness.states.before.value);
    expect(witness.states.after.utilization).not.toBe(witness.states.before.utilization);
    expect(witness.field.key).toBe(`norm-inputs.${witness.field.path}`);
    expect(witness.field.ownerWindow).toBe(`norm-${variant}-outliner`);
    if (witness.field.owner === "") expect(witness.field.path).not.toContain("[id=");
    else expect(witness.field.owner).toBe(scope(witness.field.path));
  }
});

test("browser scenario exposes every schema-owned journey step through the public harness", () => {
  const selected = matrix.artifacts.find(artifact => artifact.variant === timeTravelScenarioV1.variant)!;
  expect(selected).toBeDefined();
  expect(timeTravelScenarioV1.defaultServes.react).toContain(`:${selected.ports.react}/?plugin=${selected.variant}&role=editor&example=${selected.example}`);
  expect(timeTravelScenarioV1.defaultServes.wgpu).toContain(`:${selected.ports.wgpu}/`);
  expect(timeTravelScenarioV1.order).toEqual(matrix.journey.map((_, index) => index + 1));
  expect(timeTravelScenarioV1.stepNumbers).toEqual(timeTravelScenarioV1.order);
  expect(Object.keys(timeTravelScenarioV1.steps).map(Number)).toEqual(timeTravelScenarioV1.order);
  expect(timeTravelScenarioV1.context()).toEqual({});
});

const oracle = async (...witness: string[]): Promise<{ variant: string; check: string; problems: string[] }[]> => {
  const result = await runToolV1("uv", ["run", "--no-sync", "--offline", "python", "-I", "-B", join(import.meta.dir, "../🔮️oracle/🐍️.py"), ...witness], { root: join(import.meta.dir, "../../../../../.."), capture: true, check: false });
  expect(result.status, result.stderr).toBe(0);
  return (JSON.parse(result.stdout) as { rows: { variant: string; check: string; problems: string[] }[] }).rows;
};

test("every pinned row exists and shows the witnessed utilization under the norm oracles", async () => {
  const rows = await oracle();
  expect(rows.map(row => row.variant)).toEqual(pinned.map(artifact => artifact.variant));
  expect(rows.flatMap(row => row.problems)).toEqual([]);
}, 600_000);

test("the oracle names a row no check source builds", async () => {
  const path = join(tmpdir(), `norm-time-travel-${process.pid}.json`);
  const stale = pinned.filter(artifact => artifact.variant === "vdi3805").map(artifact => ({ ...artifact, pin: { ...artifact.pin!, check: "vdi3805.3.n.RAD-600" } }));
  writeFileSync(path, JSON.stringify({ artifacts: stale }));
  try {
    expect((await oracle(path))[0]!.problems).toContain("vdi3805: no check source builds vdi3805.3.n.RAD-600");
  } finally {
    rmSync(path, { force: true });
  }
}, 600_000);
