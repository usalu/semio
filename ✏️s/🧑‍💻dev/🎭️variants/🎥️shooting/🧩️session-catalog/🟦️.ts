import { preparedLocalSiteCatalogV1 } from "../../../🧩️catalog/🧭️session/🟦️.ts";
import type { PluginCatalogAdmissionV1 } from "@semio-tech/framework/plugin-catalog";

/** 🎥️ Admits the prepared Shooting session. */
export function preparedShootingCatalogV1(entries: unknown, playgrounds: unknown, session: unknown, variant: string, baseUrl: string, control: PluginCatalogAdmissionV1) {
  if (variant !== "shooting") throw Error("Exact Shooting variant required");
  return preparedLocalSiteCatalogV1(entries, playgrounds, session, { variant: "shooting", pluginId: "shooting", app: "s.shooting.shooting@1/*#editor" }, baseUrl, control);
}
