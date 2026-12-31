import { PLAYGROUND_SESSION } from "virtual:semio-playground-session";
import plugins from "virtual:semio-playground-plugins";
import variants from "virtual:semio-playground-variants";
import type { PluginCatalogAdmissionV1 } from "@semio-tech/framework/plugin-catalog";
import { preparedLocalSiteCatalogV1 } from "../../../🧩️catalog/🧭️session/🟦️.ts";
import identity from "./🧬️schema/🔣️.json" with { type: "json" };

/** 📸️ Composes the Remodel local site's catalog from its held session publication. */
export function composeSpecificOsCatalogV1(baseUrl: string, admission: PluginCatalogAdmissionV1) {
  if (import.meta.env.VITE_SEMIO_PLUGIN !== identity.variant) throw Error("Exact Remodel variant required");
  return { rows: preparedLocalSiteCatalogV1(plugins, variants, PLAYGROUND_SESSION, identity, baseUrl, admission) };
}
