/** 🐚️ Where every field of a site declaration goes. The shell is built from the declaration itself, so no builder can forget to hand a field on, and a field nobody has routed fails the build. */
import { siteEngineEnvironmentV1 } from "../🧩️engines/🟦️.ts";

/** 🗺️ `shell` reaches the build through the environment, `page` is embedded in the editor pages, `publication` is used by the publisher alone. */
export const SITE_DECLARATION_ROUTES_V1 = {
  site: { version: "publication", title: "page", purpose: "page", icon: "publication", budgetBytes: "publication", releaseAssets: "publication", engines: "shell", editors: "page", staticLocalStorage: "shell" },
  editor: { variant: "page", name: "page", purpose: "page", picture: "publication", example: "page", documentExample: "page" },
} as const;

/** 🗄️ Set for a site that declares `staticLocalStorage`: its documents live in the browser document library. */
export const SITE_STATIC_LOCAL_STORAGE_V1 = "SEMIO_SITE_STATIC_LOCAL_STORAGE";

/** 🏗️ The environment the shell of one declared site is built in. */
export function siteShellEnvironmentV1(site: unknown, environment: Readonly<Record<string, string | undefined>>, fallback?: readonly string[]): Readonly<Record<string, string | undefined>> {
  const engines = siteEngineEnvironmentV1(site, environment, fallback);
  if (site === undefined) return engines;
  const declared = site as Readonly<{ staticLocalStorage?: unknown; editors?: readonly object[] }>;
  for (const [fields, routes] of [[[declared], SITE_DECLARATION_ROUTES_V1.site], [declared.editors ?? [], SITE_DECLARATION_ROUTES_V1.editor]] as const) {
    for (const field of fields.flatMap((entry) => Object.keys(entry as object))) if (!(field in routes)) throw new Error(`Site declaration field ${field} is not handed on to the build`);
  }
  return { ...engines, [SITE_STATIC_LOCAL_STORAGE_V1]: declared.staticLocalStorage === true ? "1" : undefined };
}
