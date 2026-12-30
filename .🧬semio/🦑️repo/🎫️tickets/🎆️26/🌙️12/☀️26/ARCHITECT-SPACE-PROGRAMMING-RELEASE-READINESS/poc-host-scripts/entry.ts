/** 🏛️ Proof entry: one playground variant at the site root with its demo example; documents stay in the browser. */
import { S_FORMAT_CATALOG_V1 } from "../✏️s/🧑‍💻dev/🚀️entry/🧭️format-catalog/🟦️.ts";
import { composeSpecificOsCatalogV1 } from "../✏️s/🧑‍💻dev/🧩️catalog/🟦️.ts";
import { bootFrameworkOsDev } from "../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🟦️.ts";

const operation = new AbortController();
window.addEventListener("pagehide", () => operation.abort(), { once: true });
const admission = { maxBytes: 2097152, maxRows: 512, maxEdges: 4096, maxWork: 65536, deadlineMs: performance.now() + 30000, now: () => performance.now(), cancelled: () => operation.signal.aborted, progress: () => {} };
const mounted = await bootFrameworkOsDev({ formatCatalog: S_FORMAT_CATALOG_V1, variant: import.meta.env.VITE_SEMIO_PLUGIN, admission, catalogRows: composeSpecificOsCatalogV1(window.location.href, admission).rows, brands: [] });
window.addEventListener("pagehide", () => mounted.dispose(), { once: true });
