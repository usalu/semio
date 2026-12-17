import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import preflightCases from "./preflight.json" with { type: "json" };
import preflightSchema from "../🧬️schema/current-graph-preflight.json" with { type: "json" };
import { createHash } from "node:crypto";
import { tmpdir } from "node:os";
import { conformanceArgumentsV1, renderConformanceListV1, renderConformancePlanV1 } from "../../📐️conformance/⌨️command/🟦️.ts";
import scenarios from "../../📐️conformance/📋️scenarios/🔣️.json" with { type: "json" };
import { buildBackendIdsV1 } from "../../🔌️backends/🟦️.ts";
import { parseBuildInvocationV1 } from "../../🧭️invocation/🟦️.ts";
import { benchArgumentsV1 } from "../../📏️incremental/🏎️bench/⌨️command/🟦️.ts";
import { renderBenchListV1 } from "../../📏️incremental/🏎️bench/🟦️.ts";
import slo from "../../📏️incremental/🏎️bench/🎯️slo/🔣️.json" with { type: "json" };
import { renderIncrementalScenariosV1, type IncrementalScenarioSetV1 } from "../../📏️incremental/🟦️.ts";
import incremental from "../../📏️incremental/📋️scenarios/🔣️.json" with { type: "json" };
import { renderConcurrentWorkloadsV1, type ConcurrentWorkloadSetV1 } from "../../📏️incremental/🤝️concurrent/🟦️.ts";
import concurrent from "../../📏️incremental/🤝️concurrent/🎬️workloads/🔣️.json" with { type: "json" };
import vectors from "./🧫️fixtures/🔣️.json" with { type: "json" };
import { resolveLanguageV1 } from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import type { ConformanceSetV1 } from "../../📐️conformance/🟦️.ts";
import type { BenchSloSetV1 } from "../../📏️incremental/🏎️bench/🟦️.ts";

test("native graph preflight reasons match SQLite's ordered decision", () => {
  expect(new Ajv().validate(preflightSchema, preflightCases)).toBe(true);
  const db = new Database(":memory:");
  try {
    const decision = db.query("SELECT CASE WHEN NOT ?1 THEN 'authority' WHEN NOT ?2 THEN 'worker-contract' WHEN NOT ?3 THEN 'language' WHEN NOT ?4 THEN 'storage-backend' ELSE NULL END AS reason");
    for (const row of preflightCases) {
      expect((decision.get(...row.checks.map(Number)) as {reason:string|null}).reason).toBe(row.reason);
    }
  } finally { db.close(); }
});

test("the TypeScript parser and renderers reproduce the native query fixture bytes", () => {
  const observed = vectors.render.map((row) => {
    const env = "env" in row ? row.env ?? {} : {};
    const { language } = resolveLanguageV1(["en", "de"] as const, row.args, env, () => "system" in row ? row.system ?? [] : []);
    const [operation, ...args] = parseBuildInvocationV1(row.args, env).args;
    let output: string;
    if (operation === "conformance") {
      const request = conformanceArgumentsV1(args);
      if (request.operation === "list") {
        output = renderConformanceListV1(scenarios as unknown as ConformanceSetV1, language, request.json ? "json" : "text");
      } else {
        const backends = request.backends === "all" ? buildBackendIdsV1() : request.backends;
        const selection = request.scenarios === "all" ? scenarios.scenarios.map((scenario) => scenario.id) : request.scenarios;
        output = renderConformancePlanV1(backends, selection, request.json ? "json" : "text");
      }
    } else if (operation === "incremental") {
      output = renderIncrementalScenariosV1(incremental as unknown as IncrementalScenarioSetV1, language, args.includes("--json") ? "json" : "text");
    } else if (operation === "concurrency") {
      output = args.includes("--json") ? JSON.stringify(concurrent.workloads.map(({id,criteria,sessions}) => ({id,criteria,sessions:sessions.map(({id,group}) => ({id,group}))})), null, 2) : renderConcurrentWorkloadsV1(concurrent as unknown as ConcurrentWorkloadSetV1, language);
    } else {
      const request = benchArgumentsV1(args);
      output = request.json ? JSON.stringify(slo, null, 2) : renderBenchListV1(slo as unknown as BenchSloSetV1, language, "text");
    }
    return [row.id, createHash("sha256").update(output + "\n").digest("hex")];
  });
  expect(observed).toEqual(vectors.render.map(({ id, sha256 }) => [id, sha256]));
});

const binary = process.env.SEMIO_NATIVE_REPO_QUERY_TEST_BIN;
if (binary) {
  test("the repository binary emits the same query bytes from outside the checkout", () => {
    for (const row of vectors.render) {
      if ("system" in row) continue;
      const env = "env" in row ? row.env ?? {} : {};
      const result = Bun.spawnSync([binary, ...row.args], { cwd: tmpdir(), env: { ...process.env, ...env }, stdout: "pipe", stderr: "pipe" });
      expect(result.exitCode, `${row.id}: ${result.stderr.toString()}`).toBe(0);
      expect(createHash("sha256").update(result.stdout).digest("hex"), row.id).toBe(row.sha256);
    }
  });
}
