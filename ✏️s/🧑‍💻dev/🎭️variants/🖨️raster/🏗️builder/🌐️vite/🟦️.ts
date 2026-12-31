import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { specificOsDevBuildInventoryV1 } from "../../../../🧩️catalog/📦️packages/🟦️typescript/🏗️builder/🟦️.ts";
import { createFrameworkOsDevConfig } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/🏗️builder/🌐️vite/🟦️.ts";
import {stdioFormatClaimsVitePluginV1} from "../../../../../🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🧭️format-claims/🌐️vite/🟦️.ts";
import { catalogBuildInventoryV1, readStagedPlaygroundCatalogProjectionV1 } from "@semio-tech/plugin-registry/catalog-view";
import site from "../../🌐️site/🔣️.json" with { type: "json" };
import contribution from "../../🧬️schema/🔣️.json" with { type: "json" };

const workspace = fileURLToPath(new URL("../../../../../..", import.meta.url));
const inventory = specificOsDevBuildInventoryV1();
const config = createFrameworkOsDevConfig({
  inventory,
  site,
  localInventory: root => ({ ...inventory, ...catalogBuildInventoryV1(readStagedPlaygroundCatalogProjectionV1(root)) }),
  localCatalogModule: resolve(import.meta.dirname, "../../🧩️session-catalog/🌐️local.ts"),
  brands: [],
  browserSessionFactories: [],
  referencedAssets: true,
  omitUndeclaredGraph: contribution.omitUndeclaredGraph,
  browserEntry: "/@fs/" + resolve(workspace, contribution.browserEntry).replaceAll("\\", "/"),
});

export default async (...args: Parameters<typeof config>) => {
  const resolved = await config(...args);
  return { ...resolved, plugins: [stdioFormatClaimsVitePluginV1(workspace), ...(resolved.plugins ?? [])] };
};
