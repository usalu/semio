import { readFileSync } from "node:fs";
import { join } from "node:path";
import { MODULE_PLUGIN_ROUTE } from "@semio-tech/plugin-registry/deployment";
import { runOwnedCommand } from "../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️owned-execution/🟦️.ts";
import { scriptInvocationEnvironment, withScriptInvocationSignalV1, type ScriptInvocation } from "../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { runtimeCommandNameV1 } from "../../../../../../🧰️framework/🔨️modules/⚙️runtime/🏷️identity/🟦️.ts";
import { readNativeCallerAuthorityV1 } from "../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
import { repoPlaywrightBrowsersPath } from "../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";
import { PLAY_MODULE_CATALOG_FILE, type PlayModuleCatalogV1 } from "../../../📦️site/📄pages/🟦️.ts";
import type { PublishedPlayPagesV1 } from "../../../📦️site/📄pages/📦️publication/🟦️.ts";
import { servePublishedPlay } from "../🟦️.ts";
import { playRuntimeComponentIds, playScopeTargets } from "../../../🧩️runtime/🟦️.ts";
import { isNormComponent, requirePublishedNormComponentsV1 } from "./cohort.ts";
import { assertPublishedComponentSourcesV1, assertPublishedHeldBuildSourcesV1, readPublishedComponentSourceCutV1 } from "../🌳️source/🟦️.ts";

/** 🛣️ Checks the held build source for acceptance and also checks live source for a standalone release test. */
export type HeldNormRouteSourceV1 = "snapshot" | "live";

const suite = "✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️.ts";
const message = (english: string, german: string): string => `${english} / ${german}`;

/** 🔐️ Requires the original caller to select the signed release profile. */
export function requireNormReleaseV1(invocation: ScriptInvocation): void {
  if (readNativeCallerAuthorityV1(invocation.capabilities).original.buildMode !== "release") {
    throw new Error(message("Norm browser routes require the release configuration", "Norm-Browserrouten benötigen die Release-Konfiguration"));
  }
}

/** 🌍️ Keeps diagnostic route selection for standalone tests and uses every route for release acceptance. */
export function heldNormRouteEnvironmentV1(environment: NodeJS.ProcessEnv, source: HeldNormRouteSourceV1): NodeJS.ProcessEnv {
  const result = { ...environment };
  if (source === "snapshot") delete result.NORM_ROUTE_IDS;
  return result;
}

async function normSourceCutV1(pages: PublishedPlayPagesV1, signal: AbortSignal) {
  const route = MODULE_PLUGIN_ROUTE.replace(/^\//u, ""), page = join(pages.root, "modules");
  const catalog = JSON.parse(readFileSync(join(page, route, PLAY_MODULE_CATALOG_FILE), "utf8")) as PlayModuleCatalogV1;
  requirePublishedNormComponentsV1(catalog.modules.map(row => row.pluginId), playRuntimeComponentIds(playScopeTargets("standards")));
  const bindings = catalog.modules.filter(row => isNormComponent(row.pluginId)).map(row => ({ id: row.pluginId, directory: join(page, row.route, row.directory), sourceTreeDigest: row.receipt.sourceTreeDigest }));
  return readPublishedComponentSourceCutV1(bindings, signal);
}

/** 🎭️ Runs Norm browser routes in a Bun child against the held published pages on local origins.
 * The release acceptance exercises every route, and a standalone run may select specific standards.
 * The published Norm component sources are checked before and after the browser.
 * Progress streams from the child; the held reader's cancellation signal stops the child and the servers are always closed.
 * @see ../../../../🧪️tests/🧪️playrelease/release-acceptance.test.ts */
export async function runHeldNormRoutesV1(context: Readonly<{ repoRoot: string; invocation: ScriptInvocation }>, pages: PublishedPlayPagesV1, source: HeldNormRouteSourceV1): Promise<void> {
  const signal = AbortSignal.any([pages.control.signal, context.invocation.control.signal]), authority = readNativeCallerAuthorityV1(context.invocation.capabilities);
  const check = async (cut: Awaited<ReturnType<typeof normSourceCutV1>>): Promise<void> => {
    if (source === "live") await assertPublishedComponentSourcesV1(cut, authority.originalRoot, signal);
    if (source === "snapshot" || context.repoRoot !== authority.originalRoot) {
      await assertPublishedHeldBuildSourcesV1(cut, context.repoRoot, authority.originalRoot, signal);
    }
  };
  const cut = await normSourceCutV1(pages, signal);
  await check(cut);
  const service = servePublishedPlay(pages.root, pages.families);
  let failed = false;
  try {
    console.log(message(`Running the Norm browser routes at ${service.baseURL} against the ${source} source`, `Die Norm-Browserrouten laufen unter ${service.baseURL} gegen die Quelle ${source}`));
    const environment = { ...heldNormRouteEnvironmentV1(process.env, source), PLAYWRIGHT_BASE_URL: service.baseURL, PLAY_E2E_RELEASE_ORIGINS: JSON.stringify(service.origins), PLAYWRIGHT_BROWSERS_PATH: repoPlaywrightBrowsersPath(context.repoRoot) };
    await withScriptInvocationSignalV1(context.invocation, signal, original =>
      runOwnedCommand(runtimeCommandNameV1(), ["test", join(context.repoRoot, suite)], context.repoRoot, "play:norm-routes", 0, {
        deadline: pages.control,
        signal,
        output: authority.transport,
        outputStyle: "stream-without-prefixes",
        env: scriptInvocationEnvironment(original, environment),
      }).catch(error => { throw new Error(message("Norm browser routes failed", "Norm-Browserrouten fehlgeschlagen") + `: ${(error as Error).message}`, { cause: error }); }),
    );
    await check(await normSourceCutV1(pages, signal));
    console.log(message("Norm browser routes passed", "Norm-Browserrouten bestanden"));
  } catch (error) { failed = true; throw error; } finally { try { await service.stop(); } catch (error) { if (!failed) throw error; } }
}
