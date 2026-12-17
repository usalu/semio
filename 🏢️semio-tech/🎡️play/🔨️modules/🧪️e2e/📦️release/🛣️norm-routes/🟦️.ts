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
import { assertPublishedComponentSourcesV1, assertPublishedHeldBuildSourcesV1, readPublishedComponentSourceCutV1 } from "../🌳️source/🟦️.ts";

/** 🛣️ Where the Norm route suite takes its source from: the build source held by this invocation (`snapshot`) or the live checkout (`live`). */
export type HeldNormRouteSourceV1 = "snapshot" | "live";

const suite = "✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️.ts";
const message = (english: string, german: string): string => `${english} / ${german}`;

async function normSourceCutV1(pages: PublishedPlayPagesV1, signal: AbortSignal) {
  const route = MODULE_PLUGIN_ROUTE.replace(/^\//u, ""), page = join(pages.root, "modules");
  const catalog = JSON.parse(readFileSync(join(page, route, PLAY_MODULE_CATALOG_FILE), "utf8")) as PlayModuleCatalogV1;
  const bindings = catalog.modules.filter(row => /norm/u.test(row.pluginId)).map(row => ({ id: row.pluginId, directory: join(page, row.route, row.directory), sourceTreeDigest: row.receipt.sourceTreeDigest }));
  if (!bindings.length) throw new Error(message("The published pages hold no Norm module", "Die veröffentlichten Seiten enthalten kein Norm-Modul"));
  return readPublishedComponentSourceCutV1(bindings, signal);
}

/** 🛣️ Runs the complete Norm browser-route suite (every standard, both locales) in a Bun child against the held published pages served on local origins, and refuses any failed route.
 * The held Norm component sources are checked against `source` before and after the browser: the build source held by this invocation for `snapshot`, the live checkout for `live`.
 * Progress streams from the child; the held reader's cancellation signal stops the child and the servers are always closed.
 * @see ../../../../🧪️tests/🧪️playrelease/release-acceptance.test.ts */
export async function runHeldNormRoutesV1(context: Readonly<{ repoRoot: string; invocation: ScriptInvocation }>, pages: PublishedPlayPagesV1, source: HeldNormRouteSourceV1): Promise<void> {
  const signal = AbortSignal.any([pages.control.signal, context.invocation.control.signal]), authority = readNativeCallerAuthorityV1(context.invocation.capabilities);
  const check = async (cut: Awaited<ReturnType<typeof normSourceCutV1>>): Promise<void> => source === "snapshot"
    ? assertPublishedHeldBuildSourcesV1(cut, context.repoRoot, authority.originalRoot, signal)
    : assertPublishedComponentSourcesV1(cut, context.repoRoot, signal);
  const cut = await normSourceCutV1(pages, signal);
  await check(cut);
  const service = servePublishedPlay(pages.root, pages.families);
  let failed = false;
  try {
    console.log(message(`Running the Norm browser routes at ${service.baseURL} against the ${source} source`, `Die Norm-Browserrouten laufen unter ${service.baseURL} gegen die Quelle ${source}`));
    const environment = { ...process.env, PLAYWRIGHT_BASE_URL: service.baseURL, PLAY_E2E_RELEASE_ORIGINS: JSON.stringify(service.origins), PLAYWRIGHT_BROWSERS_PATH: repoPlaywrightBrowsersPath(context.repoRoot) };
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
