import type { PluginCatalogAdmissionV1 } from "@semio-tech/framework/plugin-catalog";
import { preparedLocalSiteCatalogV1 } from "../../../🧩️catalog/🧭️session/🟦️.ts";

/** 📐️ Admits CAD's held application and extension routes for the local site. */
export function preparedCadCatalogV1(entries: unknown, playgrounds: unknown, session: unknown, variant: string, baseUrl: string, control: PluginCatalogAdmissionV1) {
  if (variant !== "cad") throw Error("Exact CAD variant required");
  return preparedLocalSiteCatalogV1(entries, playgrounds, session, { variant: "cad", pluginId: "cad", app: "s.cad.cad@1/*#editor" }, baseUrl, control);
}
