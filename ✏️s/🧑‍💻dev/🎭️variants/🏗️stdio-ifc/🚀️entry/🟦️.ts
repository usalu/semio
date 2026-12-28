import { PLAYGROUND_SESSION } from "virtual:semio-playground-session";
import plugins from "virtual:semio-playground-plugins";
import variants from "virtual:semio-playground-variants";
import { preparedIfcBootCatalogV1 } from "../🧩️session-catalog/🟦️.ts";
import { bootFrameworkOsDev } from "@semio-tech/framework-os-dev";
import { S_FORMAT_CATALOG_V1 } from "../../../🚀️entry/🧭️format-catalog/🟦️.ts";
import { mountWhileDocumentActive } from "../../../🚀️entry/📴️lifetime/🟦️.ts";

const variant = import.meta.env.VITE_SEMIO_PLUGIN;
if (!/^stdio-ifc-4x3$/u.test(variant)) throw new Error("Stdio IFC development requires the IFC 4.3 variant");
const mounted = await mountWhileDocumentActive(window, (signal) => {
  const admission = {
    maxBytes: 2097152,
    maxRows: 512,
    maxEdges: 4096,
    maxWork: 65536,
    deadlineMs: performance.now() + 30000,
    now: () => performance.now(),
    cancelled: () => signal.aborted,
    progress: (event: {readonly completed: number; readonly total: number; readonly work: number}) =>
      window.dispatchEvent(new CustomEvent("semio:catalog-progress", {detail: event})),
  };
  return bootFrameworkOsDev({
    variant,
    admission,
    formatCatalog: S_FORMAT_CATALOG_V1,
    catalogRows: preparedIfcBootCatalogV1(plugins, variants, PLAYGROUND_SESSION, variant, window.location.href),
    brands: [],
  });
});
if (import.meta.hot) import.meta.hot.dispose(() => mounted.dispose());
