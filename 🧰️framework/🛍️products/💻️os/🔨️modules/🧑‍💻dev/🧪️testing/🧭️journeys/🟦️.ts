/** 🧭️ App journeys of the development runner: a suite names its variant, its interaction matrix, the product catalogues its labels come from and one test file per journey with the paths that affect it; a change selects only the affected journeys, and each journey file mounts the app on the agent's own serve instance (origin forwarded to whichever fleet machine runs the file) and runs fail-fast in English and German.
 * @see ./🧬️schema/🔣️.json
 * @see ../../../../../🦑️repo/🔨️modules/📚️library/🧪️testing/🧮️matrix/🟦️.ts */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { findWorkspaceRoot } from "@semio-tech/process/routing";
import { validateJsonSchemaSubset } from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { collectLabelReferencesV1, parseLabelReferenceV1 } from "../../../../../🦑️repo/🔨️modules/📚️library/🧪️testing/🏷️labels/🟦️.ts";
import { FLEET_SERVICE_ENVIRONMENT_V1 } from "../../../../../🦑️repo/🔨️modules/📚️library/🧪️testing/🛰️fleet-service/🟦️.ts";
import { assertMountedV1, MountRefusalV1, mountProgressLineV1, type MountStepV1 } from "../../../../../🦑️repo/🔨️modules/📚️library/🧪️testing/🏔️mount/🟦️.ts";
import { admitMatrixLabelsV1, localizeTargetV1, mountMatrixV1, openMatrixPageV1, parseMatrixV1, runMatrixRowV1, type MatrixDownloadVerifierV1, type MatrixPageV1, type MatrixRunV1, type MatrixTargetV1, type MatrixV1 } from "../../../../../🦑️repo/🔨️modules/📚️library/🧪️testing/🧮️matrix/🟦️.ts";
import { labelCatalogueSourcePathV1, productLabelCataloguesV1, type LabelCatalogueSourcesV1 } from "../🏷️catalogues/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };
import { phaseLineV1 } from "./🧾️receipts/🟦️.ts";
import {sleepUnlessAborted} from "../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";

/** 📐️ The closed policy of journey suites. */
export const JOURNEY_POLICY_V1 = schema.definitions.Policy.const;
/** 🚶️ One journey: a matrix row (or `mount`) and the paths that affect it. */
export type JourneyV1 = Readonly<{ id: string; file: string; touches: readonly string[] }>;
/** 🧭️ The journeys of one app. */
export type JourneySuiteV1 = Readonly<{ $schema: string; version: 1; app: string; variant: string; profile: "prototype" | "release"; matrix: string; catalogues: LabelCatalogueSourcesV1; mount: Readonly<{ settleMs: number; introduction?: MatrixTargetV1 }>; shared: readonly string[]; journeys: readonly JourneyV1[] }>;
/** 🎯️ One affected journey and the first changed path that selected it. */
export type AffectedJourneyV1 = Readonly<{ id: string; file: string; because: string }>;

const both = (en: string, de: string) => new MountRefusalV1(en, de);
const sleep = async (ms: number, signal: AbortSignal): Promise<void> => { await sleepUnlessAborted(ms, signal); signal.throwIfAborted(); };
const under = (path: string, prefix: string): boolean => path === prefix || path.startsWith(prefix.endsWith("/") ? prefix : prefix + "/");

/** 🛂️ Admits a suite and its matrix: unique journey ids, every journey a matrix row or `mount`, every matrix row covered by exactly one journey. */
export function parseJourneySuiteV1(value: unknown, matrixDocument: unknown): Readonly<{ suite: JourneySuiteV1; matrix: MatrixV1 }> {
  const errors = validateJsonSchemaSubset({ $ref: "#/definitions/Suite" }, value, schema);
  if (errors.length > 0) throw Error(`Invalid journey suite: ${String(errors[0]).slice(0, 300)}`);
  const suite = value as JourneySuiteV1, matrix = parseMatrixV1(matrixDocument), ids = suite.journeys.map(journey => journey.id);
  if (new Set(ids).size !== ids.length) throw Error("Journey suite repeats a journey id");
  const rows = matrix.rows.map(row => row.id).sort();
  if (JSON.stringify(ids.filter(id => id !== "mount").sort()) !== JSON.stringify(rows) || !ids.includes("mount")) throw Error("Journey suite must hold exactly one journey per matrix row and one mount journey");
  if (matrix.app !== suite.app) throw Error("Journey suite and matrix name different apps");
  return { suite, matrix };
}

/** 📖️ Reads a suite and its matrix from the workspace. */
export function readJourneySuiteV1(workspace: string, suitePath: string): Readonly<{ suite: JourneySuiteV1; matrix: MatrixV1 }> {
  const suite = JSON.parse(readFileSync(join(workspace, suitePath), "utf8")) as JourneySuiteV1;
  return parseJourneySuiteV1(suite, JSON.parse(readFileSync(join(workspace, suite.matrix), "utf8")));
}

/** 🗺️ The paths that affect each journey: its own file and `touches`, the suite's `shared` paths, the suite and matrix files, and the source of every catalogue its labels are read from — so renaming a label affects exactly the journeys that show it. */
export function journeyTriggersV1(suitePath: string, suite: JourneySuiteV1, matrix: MatrixV1): Readonly<Record<string, readonly string[]>> {
  const catalogues = (document: unknown) => [...new Set(collectLabelReferencesV1(document).map(reference => parseLabelReferenceV1(reference).catalogue))].map(name => labelCatalogueSourcePathV1(suite.catalogues[name]!));
  return Object.fromEntries(suite.journeys.map(journey => {
    const document = journey.id === "mount" ? { mount: matrix.mount, introduction: suite.mount.introduction } : { mount: matrix.mount, row: matrix.rows.find(row => row.id === journey.id)!.steps };
    return [journey.id, [...new Set([journey.file, ...journey.touches, ...suite.shared, suitePath, suite.matrix, ...catalogues(document)])]];
  }));
}

/** 🎯️ The journeys a set of changed repository paths affects, in suite order; `undefined` changes select every journey. */
export function selectAffectedJourneysV1(suitePath: string, suite: JourneySuiteV1, matrix: MatrixV1, changed: readonly string[] | undefined): readonly AffectedJourneyV1[] {
  const triggers = journeyTriggersV1(suitePath, suite, matrix);
  return suite.journeys.flatMap(journey => {
    if (changed === undefined) return [{ id: journey.id, file: journey.file, because: "*" }];
    const because = changed.find(path => triggers[journey.id]!.some(prefix => under(path, prefix)));
    return because === undefined ? [] : [{ id: journey.id, file: journey.file, because }];
  });
}

/** 🏔️ The mount phases of a development-runner app: `navigate` opens the served root, `ready` waits for the shell's ready attribute and refuses its error attribute, `settle` requires a quiet window without page faults, `introduction` closes the first-use tour when it is shown. */
export function osDevMountStepsV1(mount: JourneySuiteV1["mount"], run: MatrixRunV1): Readonly<Record<string, MountStepV1<MatrixPageV1>>> {
  const probe = `(()=>{const root=document.documentElement;const error=root.getAttribute(${JSON.stringify(JOURNEY_POLICY_V1.errorAttribute)});return error!==null?"error:"+error.slice(0,200):root.hasAttribute(${JSON.stringify(JOURNEY_POLICY_V1.readyAttribute)})?"ready":null;})()`;
  const faulted = (page: MatrixPageV1) => { const faults = page.faults(); if (faults.length > 0) throw both(`the page reported faults: ${faults.slice(0, 3).join(" | ").slice(0, 300)}`, `die Seite meldete Fehler: ${faults.slice(0, 3).join(" | ").slice(0, 300)}`); };
  return {
    navigate: (page, signal) => page.goto("/", signal),
    async ready(page, signal) {
      for (;;) {
        const state = await page.probe<string | null>(probe);
        if (state === "ready") return;
        if (state?.startsWith("error:")) throw both(`the shell failed: ${state.slice(6)}`, `die Shell schlug fehl: ${state.slice(6)}`);
        faulted(page);
        await sleep(JOURNEY_POLICY_V1.pollMs, signal);
      }
    },
    async settle(page, signal) { await sleep(mount.settleMs, signal); faulted(page); },
    async introduction(page, signal) {
      if (mount.introduction === undefined) return;
      const target = localizeTargetV1(mount.introduction, run);
      if (await page.count(target) === 0) return;
      await page.act(target, { kind: "click" }, signal);
      while (await page.count(target) > 0) await sleep(JOURNEY_POLICY_V1.pollMs, signal);
    },
  };
}

/** 🌐️ The origin of the agent's serve instance under test, forwarded to the machine that runs the file. */
export function journeyServiceOriginV1(environment: Readonly<Record<string, string | undefined>> = process.env): string {
  const origin = environment[FLEET_SERVICE_ENVIRONMENT_V1.origin];
  if (origin === undefined || !/^https?:\/\/[^/\s]+$/u.test(origin)) throw both(`the serve instance origin ${FLEET_SERVICE_ENVIRONMENT_V1.origin} is missing; run the journeys through their journeys command`, `der Ursprung der Serve-Instanz ${FLEET_SERVICE_ENVIRONMENT_V1.origin} fehlt; die Journeys über ihren Journeys-Befehl starten`);
  return origin;
}

/** 🧪️ Declares the bun tests of one journey file: one test per language, each in its own browser on the agent's instance; every label is resolved from the product catalogues in both languages before any browser starts, and the first failing phase ends the test with its reason in English and German. */
export async function osDevJourneyTestsV1(suitePath: string, journeyId: string, test: (name: string, run: () => Promise<void>, timeout: number) => unknown, verifyDownload?: MatrixDownloadVerifierV1): Promise<void> {
  const workspace = findWorkspaceRoot(), { suite, matrix } = readJourneySuiteV1(workspace, suitePath), labels = productLabelCataloguesV1(workspace, suite.catalogues);
  admitMatrixLabelsV1(matrix, labels);
  const row = journeyId === "mount" ? undefined : matrix.rows.find(candidate => candidate.id === journeyId);
  if (journeyId !== "mount" && row === undefined) throw Error(`${suite.app} has no journey ${journeyId}`);
  const budget = matrix.mount.phases.reduce((sum, phase) => sum + phase.budgetMs, 0) + (row === undefined ? 0 : row.steps.length * row.budgetMs) + 15_000;
  for (const language of JOURNEY_POLICY_V1.languages as readonly ("en" | "de")[]) test(`${suite.app} ${journeyId} ${language}`, async () => {
    const run: MatrixRunV1 = { language, labels, ...verifyDownload === undefined ? {} : { verifyDownload } }, report = (phase: Parameters<typeof mountProgressLineV1>[2], index: number, count: number) => process.stderr.write(mountProgressLineV1(language, suite.app, phase, index, count) + "\n");
    const opened = performance.now(), page = await openMatrixPageV1({ origin: journeyServiceOriginV1(), language });
    process.stderr.write(phaseLineV1("browserStartupMs", performance.now() - opened) + "\n");
    try {
      assertMountedV1(await mountMatrixV1(matrix, run, page, osDevMountStepsV1(suite.mount, run), { onPhase: report }));
      if (row !== undefined) assertMountedV1(await runMatrixRowV1(matrix, row.id, run, page, { onPhase: report }));
    } finally { await page.close(); }
  }, budget);
}
