import { testRunExitCode } from "../../📈️reporting/🟦️.ts";
import { readScenarioSelector, selectScenarios } from "../../🎬️execution-plan/🟦️.ts";
import { resolveTestLevel, testLevelBudgetMs } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎚️budget/🟦️.ts";
import { caseSelectionProblem, selectCases, selectImplementations } from "../../🔍️discovery/🎛️selection/🟦️.ts";
import { ownerShipsImplementation } from "../../🖥️host/🏗️materialization/🟦️.ts";
import { executeOne } from "../../🏃️execution/🎬️scenario/🟦️.ts";
import { readImplementationCoverage, reportsDir } from "../../📊️reporting/📋️orchestration/🟦️.ts";
import { loadClassifiedBaseline } from "../../🕸️dependencies/📋️orchestration/🟦️.ts";
import { type ComparisonProfile, type Implementation } from "@semio-tech/framework/test/adapter";
import { adapterRegistersSubject, type DiscoveredCase, type TestResult, buildCasePlan, computeCoverageMetrics, evaluateCrossSubjectParity, evaluateParity, executePipeline, formatMetrics, loadOracleRegistry, markRunComplete, oracleImplementation, pipelineRoleArtifacts, pipelineTable, probeTable, profileTable, renderDiff, renderJUnit, subjectRawInputsByScenario, summarizeRun, testCacheDir } from "../../📦️packages/🟦️typescript/🟦️.ts";
import { type TestLevel } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎚️budget/🟦️.ts";

import { Script,withIssuedResourceControlV1,type ScriptInvocation } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { runtimeWhichV1 } from "../../../../../../📦️packages/🟦️typescript/⚙️runtime/🚀️process/🟦️.ts";

/**
 * 🎭️ The case's oracle decision: which implementation serves the oracle role, or the recorded no-oracle decision. A
 * `native` reference is driven from the adapter its entry names in `hostImplementation`, and a reference whose
 * `executables` are not all on PATH is `unavailable` — the phase records the missing commands instead of dispatching.
 */
export function oracleDecision(repoRoot: string, discovered: DiscoveredCase, level: TestLevel): { implementation: Implementation | null; hostedByCase: boolean; noOracleDecision: string | null; comparison: ComparisonProfile; problem: string | null; unavailable: { oracle: string; missing: readonly string[] } | null } {
  const registry = loadOracleRegistry(repoRoot);
  const { plan } = buildCasePlan(repoRoot, discovered, level);
  if (plan.oracle === null)
    return { implementation: null, hostedByCase: false, noOracleDecision: plan.noOracleDecision, comparison: plan.comparison, problem: plan.noOracleDecision === null ? `${discovered.caseDir}: feature declares neither an oracle nor a no-oracle decision` : null, unavailable: null };
  const entry = registry.oracles.find((candidate) => candidate.id === plan.oracle);
  if (entry === undefined) return { implementation: null, hostedByCase: false, noOracleDecision: null, comparison: plan.comparison, problem: `${discovered.caseDir}: unknown oracle id ${plan.oracle}`, unavailable: null };
  const mapped = oracleImplementation(entry);
  if (mapped === undefined) return { implementation: null, hostedByCase: false, noOracleDecision: null, comparison: plan.comparison, problem: `${discovered.caseDir}: native oracle ${entry.id} names no hostImplementation to drive it from`, unavailable: null };
  if ((discovered.adapters as Record<string, string | undefined>)[mapped] === undefined)
    return { implementation: null, hostedByCase: false, noOracleDecision: null, comparison: plan.comparison, problem: `${discovered.caseDir}: oracle ${entry.id} needs a ${mapped} adapter to run in`, unavailable: null };
  const missing = (entry.executables ?? []).filter((command) => runtimeWhichV1(command) === null);
  return { implementation: mapped, hostedByCase: entry.hostPath === discovered.caseDir, noOracleDecision: null, comparison: plan.comparison, problem: null, unavailable: missing.length === 0 ? null : { oracle: entry.id, missing } };
}

/**
 * 🔬️ The languages dispatched as this case's subject: those the owner ships a package in, minus the
 * one whose adapter IS the declared oracle. An oracle registered with `hostPath` equal to the case
 * directory is an implementation written in that adapter itself — the second implementation the
 * subject is judged against — so the same adapter can never also answer as the subject. Neither can the
 * oracle-language adapter that registers no subject handler at all: it hosts a third-party reference
 * (a reader driven from that adapter) and nothing else.
 */
export function subjectImplementations(repoRoot: string, discovered: DiscoveredCase, decision: ReturnType<typeof oracleDecision>, candidates: readonly Implementation[]): Implementation[] {
  return candidates.filter((candidate) => ownerShipsImplementation(repoRoot, discovered, candidate) && !(decision.implementation === candidate && (decision.hostedByCase || !adapterRegistersSubject(repoRoot, discovered, candidate))));
}

/** 🗓️ The declared execution mode of one planned scenario — what a no-oracle substitute must match. */
export function planModeOf(repoRoot: string, discovered: DiscoveredCase, level: TestLevel, scenarioId: string): string {
  return buildCasePlan(repoRoot, discovered, level).plan.scenarios.find((scenario) => scenario.id === scenarioId)?.mode ?? "differential";
}

/** 🏃️ Runs the requested phases for every selected case and writes the run report. */
export function runPhases(repoRoot: string, segments: readonly string[], phases: readonly ("oracle" | "subject")[], invocation: ScriptInvocation): Promise<number> {
 return withIssuedResourceControlV1(invocation,"test:phases",0,async phaseControl=>{
  const { level, rest } = resolveTestLevel([...segments]);
  const cases = selectCases(repoRoot, rest);
  let scenario: string | undefined;
  try {
    scenario = readScenarioSelector(rest);
    if (scenario !== undefined) {
      if (cases.length !== 1) throw new Error("--scenario requires exactly one selected case");
      selectScenarios(buildCasePlan(repoRoot, cases[0]!, level).feature.scenarios, level, scenario);
    }
  } catch (error) {
    console.error("[test] " + (error instanceof Error ? error.message : String(error)));
    return 1;
  }
  const allResults: TestResult[] = [];
  const problems: string[] = [];
  const selectionProblem = caseSelectionProblem(rest, cases.length);
  if (selectionProblem !== undefined) problems.push(selectionProblem);
  const parity: { testId: string; profile: ComparisonProfile; equal: boolean; diffs: number }[] = [];
  const oracleUnavailable: { caseDir: string; oracle: string; missing: readonly string[] }[] = [];
  const profiles = profileTable(loadOracleRegistry(repoRoot));
  let scenarioCount = 0;

  for (const discovered of cases) {
    const decision = oracleDecision(repoRoot, discovered, level);
    if (decision.problem !== null) problems.push(decision.problem);
    const caseResults: TestResult[] = [];
    const rawInputOracle = buildCasePlan(repoRoot, discovered, level).plan.oracleInput === "subject-raw";

    const runSubjects = async (): Promise<void> => {
      if (!phases.includes("subject") && !rawInputOracle) return;
      const subjects = subjectImplementations(repoRoot, discovered, decision, selectImplementations(discovered, rest));
      if (subjects.length === 0 && selectImplementations(discovered, rest).length > 0)
        console.error(`[test] no-subject-implementation ${discovered.caseDir} (requested adapters ${selectImplementations(discovered, rest).join(", ")} host references only: the owner ships no package in their language, or the adapter is the case's own declared oracle)`);
      for (const implementation of subjects) {
        const outcome = await executeOne(repoRoot, discovered, level, "subject", implementation,invocation,phaseControl,undefined,scenario);
        caseResults.push(...outcome.results);
        problems.push(...outcome.problems);
      }
    };
    if (rawInputOracle) await runSubjects();
    if (phases.includes("oracle") && decision.unavailable !== null) {
      oracleUnavailable.push({ caseDir: discovered.caseDir, ...decision.unavailable });
      console.error(`[test] oracle-unavailable ${discovered.caseDir} (${decision.unavailable.oracle} needs ${decision.unavailable.missing.join(", ")} on PATH)`);
    }
    if (phases.includes("oracle") && decision.implementation !== null && decision.unavailable === null) {
      const outcome = await executeOne(repoRoot, discovered, level, "oracle", decision.implementation,invocation,phaseControl,rawInputOracle ? subjectRawInputsByScenario(caseResults) : undefined,scenario);
      caseResults.push(...outcome.results);
      problems.push(...outcome.problems);
    }
    if (!rawInputOracle) await runSubjects();
    scenarioCount += new Set(caseResults.map((result) => result.scenario)).size;
    allResults.push(...caseResults);

    if (!phases.includes("oracle") || !phases.includes("subject") || caseResults.length === 0) continue;

    const diffDir = testCacheDir(repoRoot, "diffs");
    mkdirSync(diffDir, { recursive: true });
    const pipelineId = buildCasePlan(repoRoot, discovered, level).plan.comparisonPipeline;
    if (decision.implementation !== null && decision.unavailable === null && pipelineId !== null) {
      const registry = loadOracleRegistry(repoRoot);
      const pipeline = pipelineTable(registry).get(pipelineId);
      const probes = probeTable(registry);
      for (const subject of caseResults.filter((result) => result.role === "subject")) {
        const oracle = caseResults.find((result) => result.role === "oracle" && result.scenario === subject.scenario);
        if (pipeline === undefined || oracle === undefined) {
          problems.push(pipeline === undefined ? `${discovered.caseDir}: comparison pipeline ${pipelineId} is not registered` : `no oracle result to compare against: ${subject.testId}`);
          continue;
        }
        const roles = pipelineRoleArtifacts([oracle, subject]);
        const { verdict, reports, problems: stageProblems } = executePipeline(repoRoot, pipeline, probes, roles.artifacts, { budgetMs: testLevelBudgetMs(level) });
        const failed = verdict.verdicts.filter((row) => !row.ok && !row.optional);
        parity.push({ testId: subject.testId, profile: decision.comparison, equal: verdict.equal && roles.problems.length === 0, diffs: failed.length + verdict.missingProbes.length });
        problems.push(...[...roles.problems, ...stageProblems].map((problem) => `${subject.testId}: ${problem}`));
        if (verdict.equal && roles.problems.length === 0) continue;
        writeFileSync(join(diffDir, `${subject.testId.replace(/[^A-Za-z0-9]+/g, "_")}.pipeline.json`), `${JSON.stringify({ verdict, artifacts: Object.fromEntries(roles.artifacts), reports: Object.fromEntries(reports) }, null, 2)}\n`);
        problems.push(`pipeline parity failed: ${subject.testId} (${failed.map((row) => `stage ${row.stage} ${row.probe} ${row.key}: ${row.reason}`).join("; ") || verdict.missingProbes.join(", ")})`);
      }
    } else if (decision.implementation !== null && decision.unavailable === null) {
      const { verdicts, unmatched } = evaluateParity(decision.comparison, caseResults, profiles);
      for (const verdict of verdicts) {
        parity.push({ testId: verdict.testId, profile: verdict.profile, equal: verdict.equal, diffs: verdict.diffs });
        if (verdict.equal) continue;
        writeFileSync(join(diffDir, `${verdict.testId.replace(/[^A-Za-z0-9]+/g, "_")}.diff.txt`), renderDiff(verdict.testId, verdict.verdict));
        problems.push(`parity failed: ${verdict.testId} (${verdict.diffs} differences)`);
      }
      for (const orphan of unmatched) problems.push(`no oracle result to compare against: ${orphan}`);
    }

    const crossPairs = evaluateCrossSubjectParity(decision.comparison, caseResults, profiles);
    for (const pair of crossPairs) {
      parity.push({ testId: pair.pair, profile: decision.comparison, equal: pair.equal, diffs: pair.diffs });
      if (!pair.equal) problems.push(`cross-subject parity failed: ${pair.pair} (${pair.diffs} differences)`);
    }
    if (decision.implementation === null && decision.noOracleDecision !== null && crossPairs.length === 0) {
      const substitutes = loadOracleRegistry(repoRoot).noOracleDecisions.find((entry) => entry.id === decision.noOracleDecision)?.substitutes ?? [];
      if (substitutes.includes("independent-implementations")) problems.push(`${discovered.caseDir}: no-oracle decision ${decision.noOracleDecision} claims the independent-implementations substitute but only one implementation ran`);
      else if (!caseResults.every((result) => ["conformance", "property", "round-trip", "error"].includes(planModeOf(repoRoot, discovered, level, result.scenario)))) {
        problems.push(
          `${discovered.caseDir}: no-oracle decision ${decision.noOracleDecision} rests on ${substitutes.join(", ")}, which only discharge a conformance, property, round-trip or error scenario — a differential scenario needs an oracle or a second implementation`,
        );
      }
    }
  }

  const exercised = new Set(allResults.map((result) => `${result.owner}::${result.case}`));
  const unexercised = cases.filter((discovered) => !exercised.has(`${discovered.owner}::${discovered.case}`));
  for (const discovered of unexercised) {
    const decision = oracleDecision(repoRoot, discovered, level);
    const why =
      decision.implementation === null && decision.noOracleDecision !== null
        ? `recorded no-oracle decision ${decision.noOracleDecision} — its evidence is discharged by the subject phase`
        : decision.unavailable !== null
          ? `oracle ${decision.unavailable.oracle} needs ${decision.unavailable.missing.join(", ")} on PATH`
          : `no implementation served the requested phase(s) ${phases.join(", ")}`;
    console.error(`[test] not-exercised ${discovered.caseDir} (${why})`);
  }

  const summary = summarizeRun(level, cases.length, scenarioCount, allResults, parity, problems, oracleUnavailable);
  const dir = reportsDir(repoRoot);
  mkdirSync(dir, { recursive: true });
  writeFileSync(join(dir, "📊️summary.json"), `${JSON.stringify(summary, null, 2)}\n`);
  writeFileSync(join(dir, "📤️results.jsonl"), allResults.map((result) => JSON.stringify(result)).join("\n") + (allResults.length > 0 ? "\n" : ""));
  writeFileSync(join(dir, "📋️junit.xml"), renderJUnit(allResults));
  const metrics = computeCoverageMetrics(repoRoot, cases, allResults, parity, loadClassifiedBaseline(repoRoot));
  writeFileSync(join(dir, "📈️metrics.json"), `${JSON.stringify(metrics, null, 2)}\n`);
  markRunComplete(dir);

  console.log(
    `[test] level=${level} cases=${summary.cases} executed=${summary.executed} passed=${summary.passed} failed=${summary.failed} errored=${summary.errored} parity=${parity.filter((row) => row.equal).length}/${parity.length}${unexercised.length > 0 ? ` not-exercised=${unexercised.length}` : ""}${oracleUnavailable.length > 0 ? ` oracle-unavailable=${oracleUnavailable.length}` : ""}`,
  );
  if (segments.includes("--metrics")) console.log(formatMetrics(metrics, readImplementationCoverage(repoRoot)));
  for (const problem of problems) console.error(`[test] ${problem}`);
  const exactParity = rest.includes("--case") && phases.includes("subject") && phases.includes("oracle");
  return testRunExitCode(summary,exactParity?unexercised.length:undefined);
 });
}

/** 🔮️ The oracle phase — proves the reference library actually supports the case before any local code exists, except an explicit byte-decoder oracle, which first receives its subject artifact. */
export class OracleScript extends Script {
  async run(segments: string[]): Promise<void> {
    process.exitCode = await runPhases(this.repoRoot, segments, ["oracle"],this.invocation);
  }
}

/** 🎯️ The subject phase — this repository's implementations, on the same inputs. */
export class SubjectScript extends Script {
  async run(segments: string[]): Promise<void> {
    process.exitCode = await runPhases(this.repoRoot, segments, ["subject"],this.invocation);
  }
}

/** ⚖️ Oracle + subject + semantic comparison + pairwise subject equivalence. */
export class ParityScript extends Script {
  async run(segments: string[]): Promise<void> {
    process.exitCode = await runPhases(this.repoRoot, segments, ["oracle", "subject"],this.invocation);
  }
}
