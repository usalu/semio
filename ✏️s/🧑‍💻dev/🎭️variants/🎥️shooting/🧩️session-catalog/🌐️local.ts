import { PLAYGROUND_SESSION } from "virtual:semio-playground-session";
import plugins from "virtual:semio-playground-plugins";
import variants from "virtual:semio-playground-variants";
import type { PluginCatalogAdmissionV1 } from "@semio-tech/framework/plugin-catalog";
import { preparedShootingCatalogV1 } from "./🟦️.ts";

/** 🎥️ Composes the local site's catalog from its held session publication. */
export function composeSpecificOsCatalogV1(baseUrl: string, admission: PluginCatalogAdmissionV1) {
  return { rows: preparedShootingCatalogV1(plugins, variants, PLAYGROUND_SESSION, import.meta.env.VITE_SEMIO_PLUGIN, baseUrl, admission) };
}
