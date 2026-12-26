import { composeSpecificOsCatalogV1 } from "@semio-tech/s-dev-catalog-ts";
import { PLAYGROUND_SESSION } from "virtual:semio-playground-session";
import { GIS_INFERENCE_PRESENTATION_V1 } from "@semio-tech/gis-gismap-js/inference/presentation";
import { onGisPageExit } from "./📴️lifetime/🟦️.ts";
import { bootFrameworkOsDev } from "@semio-tech/framework-os-dev";
import { S_FORMAT_CATALOG_V1 } from "../../../🚀️entry/🧭️format-catalog/🟦️.ts";

/** 🏔️ Mounts the declared s playground with the host's registered GIS service worker. */
export async function bootGisDevelopment(surfaceSessionFactories: Parameters<typeof bootFrameworkOsDev>[0]["surfaceSessionFactories"] = []) {
  const operation = new AbortController();
  const dispose = () => operation.abort();
  const removeExit = onGisPageExit(window, dispose);
  operation.signal.addEventListener("abort", removeExit, { once: true });
  const admission = { maxBytes: 2097152, maxRows: 512, maxEdges: 4096, maxWork: 65536, deadlineMs: performance.now() + 30000, now: () => performance.now(), cancelled: () => operation.signal.aborted, progress: (event: { readonly completed: number; readonly total: number; readonly work: number }) => window.dispatchEvent(new CustomEvent("semio:catalog-progress", { detail: event })) };
  try {
    const variant = import.meta.env.VITE_SEMIO_PLUGIN;
    if (typeof variant !== "string" || !variant) throw new Error("Specific Dev entry requires its explicit selected variant");
    const mounted = await bootFrameworkOsDev({ variant, admission, formatCatalog: S_FORMAT_CATALOG_V1, catalogRows: composeSpecificOsCatalogV1(window.location.href, admission, variant === "s" ? PLAYGROUND_SESSION : undefined).rows, brands: [], documentServices: [GIS_INFERENCE_PRESENTATION_V1], backboneWorkerFactory: () => new Worker(new URL("../🧩️service-composition/👷️worker/🟦️.ts", import.meta.url), { type: "module" }), surfaceSessionFactories });
    if (operation.signal.aborted) mounted.dispose();
    else operation.signal.addEventListener("abort", () => mounted.dispose(), { once: true });
    return { ...mounted, dispose };
  } catch (error) {
    dispose();
    throw error;
  }
}
