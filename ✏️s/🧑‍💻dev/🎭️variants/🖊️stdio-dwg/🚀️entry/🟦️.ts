import { PLAYGROUND_SESSION } from "virtual:semio-playground-session";
import plugins from "virtual:semio-playground-plugins";
import variants from "virtual:semio-playground-variants";
import { preparedXlsxBootCatalogV1 as preparedBootCatalog } from "../../📕️stdio-xlsx/🧩️session-catalog/🟦️.ts";
import { bootFrameworkOsDev } from "@semio-tech/framework-os-dev";
import { S_FORMAT_CATALOG_V1 } from "../../../🚀️entry/🧭️format-catalog/🟦️.ts";

const operation = new AbortController();
window.addEventListener("pagehide", () => operation.abort(), {once: true});
const admission = {
  maxBytes: 2097152,
  maxRows: 512,
  maxEdges: 4096,
  maxWork: 65536,
  deadlineMs: performance.now() + 30000,
  now: () => performance.now(),
  cancelled: () => operation.signal.aborted,
  progress: (event: {readonly completed: number; readonly total: number; readonly work: number}) =>
    window.dispatchEvent(new CustomEvent("semio:catalog-progress", {detail: event})),
};
const variant = import.meta.env.VITE_SEMIO_PLUGIN;
if (!/^stdio-dwg-ac10(?:18|24)$/u.test(variant)) throw new Error("Stdio DWG development requires one of its DWG variants");
const mounted = await bootFrameworkOsDev({
  variant,
  admission,
  formatCatalog: S_FORMAT_CATALOG_V1,
  catalogRows: preparedBootCatalog(plugins, variants, PLAYGROUND_SESSION, variant, window.location.href),
  brands: [],
});
if (import.meta.hot) import.meta.hot.dispose(() => mounted.dispose());
window.addEventListener("pagehide", () => mounted.dispose(), {once: true});
