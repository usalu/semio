/// <reference path="../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🌿️virtual/🟦️.d.ts" />
import { composeSpecificOsCatalogV1 } from "@semio-tech/s-dev-catalog-ts";
import { PLAYGROUND_SESSION } from "virtual:semio-playground-session";
import { GIS_INFERENCE_PRESENTATION_V1 } from "@semio-tech/gis-gismap-js/inference/presentation";
import { mountWhileDocumentActive } from "../../../🚀️entry/📴️lifetime/🟦️.ts";
import { bootFrameworkOsDev } from "@semio-tech/framework-os-dev";
import { S_FORMAT_CATALOG_V1 } from "../../../🚀️entry/🧭️format-catalog/🟦️.ts";

/** 🏔️ Mounts the declared s playground with the host's registered GIS service worker. */
export async function bootGisDevelopment(surfaceSessionFactories: Parameters<typeof bootFrameworkOsDev>[0]["surfaceSessionFactories"] = []) {
  return mountWhileDocumentActive(window, (signal) => {
    const admission = { maxBytes: 2097152, maxRows: 512, maxEdges: 4096, maxWork: 65536, deadlineMs: performance.now() + 30000, now: () => performance.now(), cancelled: () => signal.aborted, progress: (event: { readonly completed: number; readonly total: number; readonly work: number }) => window.dispatchEvent(new CustomEvent("semio:catalog-progress", { detail: event })) };
    const variant = import.meta.env.VITE_SEMIO_PLUGIN;
    if (typeof variant !== "string" || !variant) throw new Error("Specific Dev entry requires its explicit selected variant");
    return bootFrameworkOsDev({ variant, admission, formatCatalog: S_FORMAT_CATALOG_V1, catalogRows: composeSpecificOsCatalogV1(window.location.href, admission, variant === "s" ? PLAYGROUND_SESSION : undefined).rows, brands: [], documentServices: [GIS_INFERENCE_PRESENTATION_V1], backboneWorkerFactory: () => new Worker(new URL("../🧩️service-composition/👷️worker/🟦️.ts", import.meta.url), { type: "module" }), surfaceSessionFactories });
  });
}
