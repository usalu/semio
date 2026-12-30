/** 🚦️ Checks an exported Pages build under one repo capacity grant. */
import {createHash} from "node:crypto";
import {mkdirSync, mkdtempSync, readFileSync} from "node:fs";
import {join, relative, resolve} from "node:path";
import {serveStaticSite, staticSiteFindings} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {validCoreTimings} from "../acceptance/timing-contract.ts";
import {DEFERRED_STDIO_CHECKS} from "../acceptance/stdio-origin-observer.ts";
import {assertRetainedReleaseTrees} from "./retained-release.ts";
import {pagesPayloadFiles, verifyPagesPayload} from "./pages-payload.ts";
import ventilationPreviewLaw from "./ventilation-preview-evidence.json" with {type: "json"};

type Gate = () => Promise<number>;
const releaseGates = ["first", "suite", "deferredWeather", "portableWeather", "centralAir", "timings", "matrix", "accessibility", "mobileCamera", "fileDrop", "offline", "resume"] as const;
type GateName = typeof releaseGates[number];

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
  const checks: unknown[] = value.checks;
  return required.every(id => checks.some((check: unknown) => {
    if (!check || typeof check !== "object") return false;
    const row = check as {scenario?: unknown; id?: unknown; result?: unknown; ok?: unknown};
    return row.scenario === scenario && row.id === id && row.result === "pass" && row.ok === true;
  }));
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

/** 🌬️ Requires the English and German ventilation design values from the actual inspector. */
export function ventilationPreviewEvidence(report: unknown): boolean {
  return featureEvidence(report, ventilationPreviewLaw.scenario, ventilationPreviewLaw.checks);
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
  return {version: 7, passed: releaseGates, files: releaseFiles(root)};
}

/** 🔏️ Refuses a receipt for different release files or an incomplete check list. */
export function matchesReleaseAcceptance(receipt: ReturnType<typeof releaseAcceptance>, expected: ReturnType<typeof releaseAcceptance>): boolean {
  return receipt?.version === expected.version && JSON.stringify(receipt.passed) === JSON.stringify(expected.passed) &&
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
          ENERGY_EXPORTED_SITE_ROOT: candidate,
          ENERGY_OUT: focused ? process.env.ENERGY_OUT : relative(output, join(reports, "features")),
        });
        if (status !== 0 || focused) return status;
        return featureGate("ventilation preview", ventilationPreviewEvidence)();
      } finally { server.close(); }
    },
    deferredWeather: featureGate("deferred EPW origin requests", deferredWeatherEvidence),
    portableWeather: featureGate("portable weather", portableWeatherEvidence),
    centralAir: featureGate("central air", centralAirEvidence),
    timings: featureGate("core timings", validCoreTimings),
    matrix: () => run("browser-startup-matrix.ts", [candidate, "chromium", "firefox", "webkit"]),
    accessibility: () => run("browser-accessibility.ts", [candidate, join(reports, "release-accessibility.json")]),
    mobileCamera: () => run("mobile-camera.ts", [candidate, join(reports, "release-mobile-camera")]),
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
