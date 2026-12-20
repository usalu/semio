/** ⏪️ `time-travel` — the plugin-neutral end-to-end harness of non-destructive history editing. One headless Chromium, one fresh browser context per UI locale (`en`, then `de`, chosen through `navigator.language`), the steps of a plugin scenario and the shared universal journey, each verdict compared against the localized texts of the framework's own history panel.
 *
 * A scenario ({@link TimeTravelScenarioV1}) names the playground it drives, where its serve listens and the steps of its journey; a plugin owns its scenario as data, a repository-relative module whose `timeTravelScenarioV1` export this runner loads for `--scenario <module>`; a run without a scenario is universal and drives any declared playground through the mirror's own controls. Outputs under `--out`: `probe-<renderer>-<stamp>.md` (step lines, verdicts, notes, timeline, console digest), `.ndjson` (one record per verdict/note/dump) and `probe-<renderer>-<stamp>-<locale>-s<step>-<tag>.png|json`; the acceptance record `time-travel`.
 * @see ../../../../../../🔨️modules/⏪️time-travel/🧪️testing/🧩️scenario/🟦️.ts
 * @see ../../../🔌️plugin/⏪️time-travel/🦀️.rs
 * @see ../👥️two-human/🟦️.ts */
import { checkScriptInvocation, readIssuedScriptProcessEnvelopeV1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type { ScriptInvocation } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { withAcceptanceRecord, publishAcceptanceCheckResult, acceptanceCheckResult } from "../../../../../🦑️repo/🔨️modules/🧪️test/🎯️acceptance/📋️orchestration/🟦️.ts";
import { timeTravelServeRequestV1, type TimeTravelPlaygroundV1 } from "./🚀️boot/🟦️.ts";
import { adoptCatalogProjectionRootV1 } from "../../../🔌️plugin/📇️registry/📖️catalog-view/🟦️.ts";
import {readBuildMode} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
import {loadFrameworkOsPlaygroundCatalog} from "../../../../../🦑️repo/🔨️modules/📚️library/🎮️playground/📚️catalog/🟦️.ts";
import { ensureDevServe, devServePortV1 } from "../../🚀️local-hub/🏃️execution/🟦️.ts";
import { existsSync } from "node:fs";
import { isAbsolute, join, relative, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import type { TimeTravelScenarioV1 } from "@semio-tech/framework-time-travel-ts/testing/scenario";
import { configure, routeUrl, flagValue } from "../../../../../../🔨️modules/⏪️time-travel/📦️packages/🟦️typescript/🧪️testing/🧭️arguments/🟦️.ts";
import { serveOrigin, universalRoute, renderer, setUniversalRoute, OUT, base, locales, chordLocales, ndjsonPath } from "../../../../../../🔨️modules/⏪️time-travel/📦️packages/🟦️typescript/🧪️testing/🧠️state/🟦️.ts";
import { runProbe } from "./🎪️run/🟦️.ts";
import { timeTravelAcceptanceStatusV1 } from "./✅️outcome/🟦️.ts";

//#region 🔖️Arguments

const CHECK_ID = "time-travel";

/** 🧩️ Loads the scenario a plugin owns from the repository-relative module named by `--scenario`; the module must stay inside the repository and export `timeTravelScenarioV1`. */
async function loadScenario(repoRoot: string, modulePath: string): Promise<TimeTravelScenarioV1<object>> {
  const absolute = resolve(repoRoot, modulePath);
  const inside = relative(repoRoot, absolute);
  if (isAbsolute(modulePath) || inside.startsWith("..") || isAbsolute(inside) || !existsSync(absolute)) throw new Error(`--scenario names a module inside the repository that exists: ${modulePath}`);
  const exported = ((await import(pathToFileURL(absolute).href)) as { timeTravelScenarioV1?: TimeTravelScenarioV1<object> }).timeTravelScenarioV1;
  if (exported === undefined || typeof exported.variant !== "string" || typeof exported.context !== "function") throw new Error(`${modulePath} exports no timeTravelScenarioV1`);
  return exported;
}
//#endregion 🔖️Arguments
//#region 🔖️Main

/** 🚦️ `time-travel [--serve <url>] [--renderer react|wgpu] [--locales en,de] [--chords en,de] [--only 1,2,…]
 * [--folder-at 1|5] [--long-history <mutations>] [--out <dir>] [--scenario <module>] [--universal] [--variant <declared variant>] [--explore]` — reuses the serve answering at `--serve` (the
 * scenario's default per renderer) or starts the catalog-admitted variant there for the run ({@link ensureDevServe}; stopped
 * after it), drives every locale, writes the report under `--out`, publishes the `time-travel` acceptance record (pass only
 * when every verdict passes with no uncaught page error, hard guest fault or invalidating navigation) and exits non-zero otherwise. Ctrl-C stops
 * after the running step and still writes the report. */
export async function runTimeTravelCli(invocation: ScriptInvocation, repoRoot: string, defaultOutDir: string, segments: readonly string[]): Promise<void> {
  checkScriptInvocation(invocation);
  const profile = readBuildMode((readIssuedScriptProcessEnvelopeV1(invocation).capabilities as {buildMode?:unknown}).buildMode);
  const scenarioModule = flagValue(segments, "--scenario");
  if (scenarioModule === undefined && !segments.includes("--universal")) throw new Error("a run without a scenario is universal: pass --universal --variant <declared variant> --serve <url>, or --scenario <repository-relative module of the plugin that owns a scenario>");
  const scenarioDefinition = scenarioModule === undefined ? undefined : await loadScenario(repoRoot, scenarioModule);
  configure(segments, defaultOutDir, invocation.control.signal, scenarioDefinition);
  const startedAt = new Date();
  const serveUrl = `${serveOrigin}/`;
  await withAcceptanceRecord(
    repoRoot,
    CHECK_ID,
    async () => {
      let variant: string | null = null;
      const startServe = async () => {
        const request = timeTravelServeRequestV1({ activated: segments.includes("--activated"), universal: universalRoute !== null, url: routeUrl(), renderer, explicit: flagValue(segments, "--variant"), scenarioVariant: scenarioDefinition?.variant, profile, port: devServePortV1(serveUrl), logPath: join(OUT, `${base}-serve.log`) }, loadFrameworkOsPlaygroundCatalog<TimeTravelPlaygroundV1>(adoptCatalogProjectionRootV1(repoRoot)));
        variant = request.variant;
        if (universalRoute !== null) {
          const route = new URL(universalRoute);
          route.searchParams.set("plugin", variant);
          setUniversalRoute(route.href);
        }
        await (await import("../../../../../🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🧰️preparation/🟦️.ts")).prepareRepositoryBrowserV1(repoRoot,invocation);
        return ensureDevServe({ ...request, hubUrl: request.hubUrl ?? undefined, repoRoot, signal: invocation.control.signal, onProgress: (_status, line) => console.log(line) });
      };
      const serve = await startServe().catch((error: unknown) => (error instanceof Error ? error : new Error(String(error))));
      if (serve instanceof Error) {
        const reason = serve.message.split("\n")[0]!.slice(0, 200);
        publishAcceptanceCheckResult(repoRoot, acceptanceCheckResult({ check: CHECK_ID, status: "blocked", startedAt, measured: { serve: serveUrl, renderer, variant: variant ?? "none", cancelled: invocation.control.signal.aborted }, summary: { en: `no ${renderer} ${variant ?? "declared playground"} serve at ${serveUrl}: ${reason}`, de: `kein ${renderer}-Server für ${variant ?? "den deklarierten Playground"} unter ${serveUrl}: ${reason}` } }));
        process.exitCode = 1;
        return;
      }
      try {
        const run = await runProbe(repoRoot);
        const cancelled = invocation.control.signal.aborted;
        const status = timeTravelAcceptanceStatusV1({ ...run, cancelled });
        const failing = run.failing.slice(0, 8).join(", ");
        const invalidated = run.invalidatedBy !== null;
        publishAcceptanceCheckResult(
          repoRoot,
          acceptanceCheckResult({
            check: CHECK_ID,
            status,
            startedAt,
            measured: { renderer, variant: variant ?? "none", serve: routeUrl(), locales: locales.join(","), chords: [...chordLocales].join(","), verdicts: run.verdicts, passed: run.passed, failed: run.failed, uncaught: run.uncaught, hard: run.hard, cancelled, invalidated },
            summary: {
              en: `${invalidated ? `Unexpected navigation invalidated the run (${run.invalidatedBy}). ` : ""}${run.passed}/${run.verdicts} time-travel verdicts pass on ${renderer} (${locales.join(", ")}). There were ${run.uncaught} uncaught page errors and ${run.hard} hard faults.${failing ? ` Failed checks include ${failing}.` : ""}`.slice(0, 1900),
              de: `${invalidated ? `Eine unerwartete Navigation hat den Lauf ungültig gemacht (${run.invalidatedBy}). ` : ""}${run.passed}/${run.verdicts} Zeitreise-Prüfungen bestehen auf ${renderer} (${locales.join(", ")}). Es gab ${run.uncaught} unbehandelte Seitenfehler und ${run.hard} harte Fehler.${failing ? ` Zu den fehlgeschlagenen Prüfungen gehören ${failing}.` : ""}`.slice(0, 1900),
            },
            evidence: [run.mdPath, ndjsonPath],
          }),
        );
        if (status !== "pass") process.exitCode = 1;
      } finally {
        await serve.stop();
      }
    },
    (error) => /ECONNREFUSED|ERR_CONNECTION_REFUSED/u.test(String(error)),
  );
}
//#endregion 🔖️Main
