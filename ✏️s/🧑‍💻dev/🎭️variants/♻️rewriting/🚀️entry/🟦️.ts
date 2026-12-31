import { REWRITING_BOARD_SESSION_FACTORIES } from "./🧩️board.ts";
import { S_FORMAT_CATALOG_V1 } from "../../../🚀️entry/🧭️format-catalog/🟦️.ts";
import { composeSpecificOsCatalogV1 } from "@semio-tech/s-dev-catalog-ts";
import { bootFrameworkOsDev } from "@semio-tech/framework-os-dev";
import { onDocumentExit } from "../../../🚀️entry/📴️lifetime/🟦️.ts";

const operation = new AbortController();
const dispose = () => operation.abort();
const removeExit = onDocumentExit(window, dispose);
operation.signal.addEventListener("abort", removeExit, { once: true });
const admission = { maxBytes: 2097152, maxRows: 512, maxEdges: 4096, maxWork: 65536, deadlineMs: performance.now() + 30000, now: () => performance.now(), cancelled: () => operation.signal.aborted, progress: (event: { readonly completed: number; readonly total: number; readonly work: number }) => window.dispatchEvent(new CustomEvent("semio:catalog-progress", { detail: event })) };
try {
  const variant = import.meta.env.VITE_SEMIO_PLUGIN;
  if (variant !== "trinity-rewriting") throw new Error("Graph rewriting Dev entry requires its explicit selected variant");
  const mounted = await bootFrameworkOsDev({ formatCatalog: S_FORMAT_CATALOG_V1, variant, admission, catalogRows: composeSpecificOsCatalogV1(window.location.href, admission).rows, brands: [], surfaceSessionFactories: REWRITING_BOARD_SESSION_FACTORIES });
  if (operation.signal.aborted) mounted.dispose();
  else operation.signal.addEventListener("abort", () => mounted.dispose(), { once: true });
  if (import.meta.hot) import.meta.hot.dispose(dispose);
} catch (error) {
  dispose();
  throw error;
}
