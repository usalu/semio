import { specificOsDevBuildInventoryV1 } from "../../../../🧩️catalog/📦️packages/🟦️typescript/🏗️builder/🟦️.ts";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { createFrameworkOsDevConfig } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/🏗️builder/🌐️vite/🟦️.ts";
import contribution from "../../🧬️schema/🔣️.json" with { type: "json" };
import site from "../../🌐️site/🔣️.json" with { type: "json" };
const workspace = fileURLToPath(new URL("../../../../../..", import.meta.url));
const inventory = specificOsDevBuildInventoryV1();
export default createFrameworkOsDevConfig({ inventory, site, referencedAssets: true, localCatalogModule: resolve(import.meta.dirname, "../../🧩️session-catalog/🌐️local.ts"), brands: [], browserSessionFactories: [], browserEntry: "/@fs/" + resolve(workspace, contribution.browserEntry).replaceAll("\\", "/") });
