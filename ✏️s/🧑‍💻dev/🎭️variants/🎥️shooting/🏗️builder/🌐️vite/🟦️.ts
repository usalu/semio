import { specificOsDevBuildInventoryV1 } from "../../../../🧩️catalog/📦️packages/🟦️typescript/🏗️builder/🟦️.ts";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { createFrameworkOsDevConfig } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/🏗️builder/🌐️vite/🟦️.ts";
import contribution from "../../🧬️schema/🔣️.json" with { type: "json" };
import { catalogBuildInventoryV1, readRequiredCatalogProjectionV1 } from "@semio-tech/plugin-registry/catalog-view";
const workspace = fileURLToPath(new URL("../../../../../..", import.meta.url));
const inventory = specificOsDevBuildInventoryV1();
export default createFrameworkOsDevConfig({ inventory, localInventory: root => ({ ...inventory, ...catalogBuildInventoryV1(readRequiredCatalogProjectionV1(root)) }), brands: [], browserSessionFactories: contribution.browserSessionFactories, browserEntry: "/@fs/" + resolve(workspace, contribution.browserEntry).replaceAll("\\", "/"), localCatalogModule: resolve(import.meta.dirname, "../../🧩️session-catalog/🌐️local.ts") });
