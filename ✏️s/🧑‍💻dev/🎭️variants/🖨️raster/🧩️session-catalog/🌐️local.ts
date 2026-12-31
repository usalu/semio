import { PLAYGROUND_SESSION } from "virtual:semio-playground-session";
import plugins from "virtual:semio-playground-plugins";
import variants from "virtual:semio-playground-variants";
import type { PluginCatalogAdmissionV1 } from "@semio-tech/framework/plugin-catalog";
import { preparedLocalSiteCatalogV1 } from "../../../🧩️catalog/🧭️session/🟦️.ts";
import identity from "./🧬️schema/🔣️.json" with { type: "json" };

/** 🖨️ Composes Raster's catalog from the verified local site session. */
export function composeSpecificOsCatalogV1(baseUrl: string, admission: PluginCatalogAdmissionV1) {
  if (import.meta.env.VITE_SEMIO_PLUGIN !== identity.variant) throw new Error("Exact Raster variant required");
  return { rows: preparedLocalSiteCatalogV1(plugins, variants, PLAYGROUND_SESSION, identity, baseUrl, admission) };
}
