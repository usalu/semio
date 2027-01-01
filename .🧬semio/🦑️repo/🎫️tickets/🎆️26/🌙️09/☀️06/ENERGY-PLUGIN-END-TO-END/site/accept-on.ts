/** 🚦️ Checks an exported Pages build under one repo capacity grant. */
import {createHash} from "node:crypto";
import {mkdirSync, mkdtempSync, readFileSync} from "node:fs";
import {join, relative, resolve} from "node:path";
import {serveStaticSite, staticSiteFindings} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import accessibility from "../acceptance/accessibility-viewports.json" with {type: "json"};
import resultsCadenceLaw from "../acceptance/results-cadence.fixture.json" with {type: "json"};
import {validCoreTimings} from "../acceptance/timing-contract.ts";
import timingContract from "../acceptance/timing-contract.json" with {type: "json"};
import {DEFERRED_STDIO_CHECKS} from "../acceptance/stdio-origin-observer.ts";
import {completeReleaseScenarioEvidence, exactScenarioOrder, releaseRequiredChecks, releaseScenarioIds} from "../acceptance/scenario-inventory.ts";
import {assertRetainedReleaseTrees} from "./retained-release.ts";
import {pagesPayloadFiles, verifyPagesPayload} from "./pages-payload.ts";
import ventilationPreviewLaw from "./ventilation-preview-evidence.json" with {type: "json"};
import ventilationEditHistoryLaw from "./ventilation-edit-history-evidence.json" with {type: "json"};
import storedVersionCopyLaw from "./stored-version-copy-evidence.json" with {type: "json"};
import gbxmlRootLaw from "./gbxml-root-route-evidence.json" with {type: "json"};
import energyPlusOpeningLaw from "./energyplus-opening-evidence.json" with {type: "json"};
import energyPlusAirflowLaw from "./energyplus-airflow-evidence.json" with {type: "json"};
import nativeJsonLaw from "./native-json-route-evidence.json" with {type: "json"};
import chartTouchLaw from "./chart-touch-evidence.json" with {type: "json"};

type Gate = () => Promise<number>;
const releaseGates = ["first", "suite", "deferredWeather", "portableWeather", "centralAir", "timings", "matrix", "accessibility", "mobileCamera", "windowShade", "fileDrop", "offline", "resume"] as const;
type GateName = typeof releaseGates[number];

/** 🧑‍🦯️ Requires distinct, passing scans and trusted preview control observations in every release language. */
export function accessibilityEvidence(report: unknown): boolean {
  if (!Array.isArray(report) || report.length !== accessibility.languages.length * accessibility.views.length) return false;
  return accessibility.languages.every(({language}) => accessibility.views.every(view => {
    const rows = report.filter(row => row?.language === language && row.view === view);
    if (rows.length !== 1) return false;
    const [row] = rows;
    return Array.isArray(row.violations) && row.violations.length === 0 &&
      (view !== "editor" || accessibility.previewFocusChecks.every(key => row.previewFocus?.[key] === true));
  }));
}

export const CENTRAL_AIR_CHECKS = ["central-air fixture accepted", "imported loop is listed", "SI display selected", "air loop selected", "English central-air preview", "SI temperatures and fan pressure", "coil and terminal preview", "IP display selected", "IP temperatures and pressure", "German selected", "German central-air preview", "German labels and reheat", "SI display restored", "English restored", "fan pressure edit reaches the preview", "undo restores the original fan pressure", "redo reapplies the fan pressure", "annual simulation completes", "results window opens", "annual summary opens", "purchased fan meter is nonzero", "purchased heating fuel meter is nonzero"] as const;

const CENTRAL_AIR_EXCHANGE_CHECKS = [
  "en: export action dispatched",
  "en refusal explains how to preserve the central-air design",
  "en refused export produces no file",
  "de: export action dispatched",
  "de refusal explains how to preserve the central-air design",
  "de refused export produces no file",
  "native JSON retains the authored air system and its references",
  "reopened JSON retains the full authored air graph and schedule values",
] as const;

export const PORTABLE_WEATHER_CHECKS = [
  "producer uses the personal EPW",
  "the kept, pinned EPW reopens with its monthly climate preview",
  "model contains the complete EPW and its exact selected snapshot pin",
  "personal station survives independent import",
  "independent import uses the same weather and results",
  "an export after clearing includes neither the link nor the private file",
] as const;

function featureEvidence(report: unknown, scenario: string, required: readonly string[]): boolean {
  if (!report || typeof report !== "object") return false;
  const value = report as {failed?: unknown; missing?: unknown; checks?: unknown};
  if (value.failed !== 0 || value.missing !== 0 || !Array.isArray(value.checks)) return false;
  const expected = new Set(required), observed = new Set<string>();
  for (const check of value.checks as unknown[]) {
    if (!check || typeof check !== "object") continue;
    const row = check as {scenario?: unknown; id?: unknown; result?: unknown; ok?: unknown};
    if (row.scenario !== scenario || typeof row.id !== "string" || !expected.has(row.id)) continue;
    if (observed.has(row.id) || row.result !== "pass" || row.ok !== true) return false;
    observed.add(row.id);
  }
  return observed.size === required.length;
}

/** 🌬️ Requires central-air simulation, bilingual disclosure and native model exchange. */
export function centralAirEvidence(report: unknown): boolean {
  return featureEvidence(report, "central-air", [
    ...CENTRAL_AIR_CHECKS,
    "Denver weather selected",
    "English simulation approximation is disclosed",
    "German simulation approximation is disclosed",
  ]) && featureEvidence(report, "central-air-exchange", CENTRAL_AIR_EXCHANGE_CHECKS);
}

/** ⛅️ Requires the cold and explicit-import observations from the candidate origin. */
export function deferredWeatherEvidence(report: unknown): boolean {
  return featureEvidence(report, "imported-weather", DEFERRED_STDIO_CHECKS);
}

/** 🌬️ Requires bilingual ventilation previews, exact invalid edits and edit history. */
export function ventilationPreviewEvidence(report: unknown): boolean {
  return [ventilationPreviewLaw, ventilationEditHistoryLaw].every(law => featureEvidence(report, law.scenario, law.checks));
}

/** 📂️ Requires exact prior-revision recovery into a separate document in the candidate browser. */
export function storedVersionCopyEvidence(report: unknown): boolean {
  return featureEvidence(report, storedVersionCopyLaw.scenario, storedVersionCopyLaw.checks);
}

/** 🧭️ Requires qualified and UTF-16 gbXML imports and bilingual malformed-file refusals and both foreign roots. */
export function gbxmlRootEvidence(report: unknown): boolean {
  return featureEvidence(report, gbxmlRootLaw.scenario, gbxmlRootLaw.checks);
}

/** 🚪️ Requires the actual bilingual epJSON and IDF opening loss observations. */
export function energyPlusOpeningEvidence(report: unknown): boolean {
  return featureEvidence(report, energyPlusOpeningLaw.scenario, energyPlusOpeningLaw.checks);
}

/** 🌬️ Requires the actual skipped-wall warning and saved all-exterior airflow in both languages. */
export function energyPlusAirflowEvidence(report: unknown): boolean {
  return featureEvidence(report, energyPlusAirflowLaw.scenario, energyPlusAirflowLaw.checks);
}

/** 📥️ Requires a native JSON document to open as the authored Energy model. */
export const RESULTS_CADENCE_CHECKS = [
  "cadence: both distinct traces offered",
  ...resultsCadenceLaw.options.map((label, index) => `cadence: ${label} has ${resultsCadenceLaw.points[index]} chart points`),
  "cadence: CSV preserves both source cadences",
  "output authoring: add hourly",
  "output authoring: daily edit retained",
  "output authoring: add second same-key hourly",
  "output authoring: English titles distinguish cadence",
  "output authoring: German titles distinguish cadence",
  "output authoring: delete is localized",
  "output authoring: delete retains only daily",
  "output authoring: undo restores both",
  "output authoring: redo deletes only hourly",
];

export const RESULTS_VARIATION_CHECKS = [
  "variation preview lists baseline and ordered settings",
  "variation input validation removes rows",
  "variation preview is German and retains the plan"
];

/** 📈️ Requires the actual selection and export evidence for distinct reporting cadences. */
export function resultsCadenceEvidence(report: unknown): boolean {
  return featureEvidence(report, "resultsrun", RESULTS_CADENCE_CHECKS) && featureEvidence(report, "results", RESULTS_VARIATION_CHECKS);
}

export function nativeJsonEvidence(report: unknown): boolean {
  return featureEvidence(report, nativeJsonLaw.scenario, nativeJsonLaw.checks);
}

/** 📲️ Requires candidate-browser chart touch, localized values, isolation and viewport bounds. */
export function chartTouchEvidence(report: unknown): boolean {
  return featureEvidence(report, chartTouchLaw.scenario, chartTouchLaw.checks);
}

/** 🌧️ Requires exact EPW storage, independent replay and private attachment removal. */
export function portableWeatherEvidence(report: unknown): boolean {
  return featureEvidence(report, "portable-weather", PORTABLE_WEATHER_CHECKS);
}

function releaseFiles(root: string): Record<string, string> {
  return Object.fromEntries(["storage-worker.js", "release.json", "404.html", "index.html", ".nojekyll"].map(name =>
    [name, createHash("sha256").update(readFileSync(join(root, name))).digest("hex")],
  ));
}

function matchesReleaseFiles(actual: Record<string, string> | undefined, expected: Record<string, string>): boolean {
  return Object.entries(expected).every(([name, hash]) => actual?.[name] === hash);
}

/** 🧾️ Identifies the browser-tested entrypoints and the manifest that names their immutable trees. */
export function releaseAcceptance(root: string) {
  return {version: 38, passed: releaseGates, scenarios: releaseScenarioIds, checks: releaseRequiredChecks, files: releaseFiles(root)};
}

/** 🔏️ Refuses a receipt for different release files or an incomplete check list. */
export function matchesReleaseAcceptance(receipt: ReturnType<typeof releaseAcceptance>, expected: ReturnType<typeof releaseAcceptance>): boolean {
  return receipt?.version === expected.version && JSON.stringify(receipt.passed) === JSON.stringify(expected.passed) &&
    exactScenarioOrder(receipt.scenarios, expected.scenarios) && JSON.stringify(receipt.checks) === JSON.stringify(expected.checks) &&
    matchesReleaseFiles(receipt.files, expected.files);
}

/** 🔄️ Binds the open-tab upgrade checks to the exact predecessor and replacement releases. */
export function releaseUpgradeAcceptance(previous: string, candidate: string, locale: "en" | "de") {
  verifyPagesPayload(pagesPayloadFiles(previous));
  verifyPagesPayload(pagesPayloadFiles(candidate));
  assertRetainedReleaseTrees(previous, candidate);
  return {version: 2, locale, previous: releaseFiles(previous), candidate: releaseFiles(candidate)};
}

/** 🧷️ Checks the browser-tested pair against the release bytes being staged. */
export function matchesReleaseUpgradeAcceptance(receipt: ReturnType<typeof releaseUpgradeAcceptance>, previous: string, candidate: string): boolean {
  return receipt?.version === 2 && (receipt.locale === "en" || receipt.locale === "de") &&
    matchesReleaseFiles(receipt.previous, releaseFiles(previous)) && matchesReleaseFiles(receipt.candidate, releaseFiles(candidate));
}

/** 🧪️ Runs each required check in order and returns the first failing exit status. */
export async function acceptCandidate(focused: boolean, skipFirst: boolean, gates: Record<GateName, Gate>): Promise<number> {
  const required: readonly GateName[] = focused ? (skipFirst ? ["suite"] : ["first", "suite"]) : releaseGates;
  for (const name of required) {
    const status = await gates[name]();
    if (status !== 0) return status;
  }
  return 0;
}

if (import.meta.main) {
  const [folder, ...scenarios] = process.argv.slice(2);
  if (!folder) throw new Error("Provide an exported Energy site folder and optional acceptance scenario selectors");
  const candidate = resolve(folder);
  verifyPagesPayload(pagesPayloadFiles(candidate));
  const findings = staticSiteFindings(candidate);
  if (findings.length) throw new Error(findings.join("\n"));

  const ticket = resolve(import.meta.dirname, "..");
  const workspace = resolve(import.meta.dirname, "../../../../../../../..");
  const output = join(ticket, "🗑️generated");
  mkdirSync(output, {recursive: true});
  const focused = scenarios.length > 0;
  const reports = focused ? output : mkdtempSync(join(output, "release-browser-"));
  const acceptancePath = join(reports, "release-acceptance.json");
  const acceptance = focused ? undefined : releaseAcceptance(candidate);
  const run = (file: string, args: string[], env: Record<string, string | undefined> = process.env) => {
    console.log(`[energy-release] ${file}`);
    return Bun.spawn([process.execPath, join(ticket, "acceptance", file), ...args], {cwd: workspace, env, stdout: "inherit", stderr: "inherit"}).exited;
  };
  const featureGate = (label: string, check: (report: unknown) => boolean) => async () => {
    try {
      const report = JSON.parse(readFileSync(join(reports, "features", "report.json"), "utf8"));
      if (check(report)) return 0;
    } catch {}
    console.error(`[energy-release] ${label} acceptance evidence is missing or incomplete`);
    return 1;
  };
  process.exitCode = await acceptCandidate(focused, process.env.FIRST_VISIT === "no", {
    first: () => run("first-visit.ts", [candidate, join(reports, "first-visit")]),
    suite: async () => {
      const {server, url} = await serveStaticSite(candidate);
      try {
        const address = new URL(url);
        address.searchParams.set("plugin", "energy");
        const status = await run("run.ts", scenarios, {
          ...process.env,
          ENERGY_URL: address.href,
          ENERGY_BROWSER: focused ? process.env.ENERGY_BROWSER : "chromium",
          ENERGY_LARGE_ZONES: focused ? process.env.ENERGY_LARGE_ZONES : String(timingContract.largeModelZones),
          ENERGY_EXPORTED_SITE_ROOT: candidate,
          ENERGY_OUT: focused ? process.env.ENERGY_OUT : relative(output, join(reports, "features")),
        });
        if (status !== 0 || focused) return status;
        const scenarioStatus = await featureGate("complete scenario suite", completeReleaseScenarioEvidence)();
        if (scenarioStatus !== 0) return scenarioStatus;
        const previewStatus = await featureGate("ventilation preview", ventilationPreviewEvidence)();
        if (previewStatus !== 0) return previewStatus;
        const recoveryStatus = await featureGate("stored-version copy", storedVersionCopyEvidence)();
        if (recoveryStatus !== 0) return recoveryStatus;
        const importStatus = await featureGate("natural-file import", report => gbxmlRootEvidence(report) && nativeJsonEvidence(report) && energyPlusOpeningEvidence(report) && energyPlusAirflowEvidence(report))();
        if (importStatus !== 0) return importStatus;
        const cadenceStatus = await featureGate("results reporting cadence", resultsCadenceEvidence)();
        if (cadenceStatus !== 0) return cadenceStatus;
        return featureGate("chart touch", chartTouchEvidence)();
      } finally { server.close(); }
    },
    deferredWeather: featureGate("deferred EPW origin requests", deferredWeatherEvidence),
    portableWeather: featureGate("portable weather", portableWeatherEvidence),
    centralAir: featureGate("central air", centralAirEvidence),
    timings: featureGate("core timings", validCoreTimings),
    matrix: () => run("browser-startup-matrix.ts", [candidate, "chromium", "firefox", "webkit"]),
    accessibility: async () => {
      const report = join(reports, "release-accessibility.json");
      const status = await run("browser-accessibility.ts", [candidate, report]);
      if (status !== 0) return status;
      try {
        if (accessibilityEvidence(JSON.parse(readFileSync(report, "utf8")))) return 0;
      } catch {}
      console.error("[energy-release] accessibility scans or preview control observations are missing or incomplete");
      return 1;
    },
    mobileCamera: () => run("mobile-camera.ts", [candidate, join(reports, "release-mobile-camera")]),
    windowShade: () => run("window-shade-preview.ts", [candidate, join(reports, "release-window-shade")]),
    fileDrop: () => run("file-drop.ts", [candidate, join(reports, "release-file-drop")]),
    offline: () => run("offline-reload.ts", [candidate, join(reports, "release-offline")]),
    resume: () => run("startup-pages-cancel.ts", [candidate, join(reports, "release-resume")]),
  });
  if (process.exitCode === 0 && acceptance) {
    verifyPagesPayload(pagesPayloadFiles(candidate));
    if (!matchesReleaseAcceptance(acceptance, releaseAcceptance(candidate))) throw new Error("The exported release changed during browser acceptance");
    const findings = staticSiteFindings(candidate);
    if (findings.length) throw new Error(findings.join("\n"));
    await Bun.write(acceptancePath, JSON.stringify(acceptance, null, 2) + "\n");
    console.log(`[energy-release] passed ${acceptancePath}`);
  }
}
