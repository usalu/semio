import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { catalogBuildInventoryV1, readRequiredCatalogProjectionV1, type GeneratedCatalogProjection } from "@semio-tech/plugin-registry/catalog-view";
import { specificOsDevBuildInventoryV1 } from "../../../../🧩️catalog/📦️packages/🟦️typescript/🏗️builder/🟦️.ts";
import { createFrameworkOsDevConfig } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/🏗️builder/🌐️vite/🟦️.ts";
import {stdioFormatClaimsVitePluginV1} from "../../../../../🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🧭️format-claims/🌐️vite/🟦️.ts";
import contribution from "../../🧬️schema/🔣️.json" with { type: "json" };

const workspace = fileURLToPath(new URL("../../../../../..", import.meta.url));

const inventory = specificOsDevBuildInventoryV1();
/** 📦️ Projects the held CAD catalog into the browser builder's asset delivery inputs. */
export function localCadBuildInventoryV1(projection: GeneratedCatalogProjection) {
  const local = catalogBuildInventoryV1(projection);
  const playgrounds = local.playgrounds.map(playground => ({
    ...playground,
    assets: playground.assets
      .filter(asset => asset.app === undefined || asset.app === playground.app)
      .map(({ app: _app, ...asset }) => asset),
  }));
  return { ...inventory, ...local, playgrounds };
}

const config = createFrameworkOsDevConfig({
  inventory,
  site: { staticLocalStorage: true },
  localInventory: root => localCadBuildInventoryV1(readRequiredCatalogProjectionV1(root)),
  localCatalogModule: resolve(import.meta.dirname, "../../🧩️session-catalog/🌐️local.ts"),
  brands: [],
  browserSessionFactories: [],
  browserEntry: "/@fs/" + resolve(workspace, contribution.browserEntry).replaceAll("\\", "/"),
});

export default async (...args: Parameters<typeof config>) => {
  const resolved = await config(...args);
  return { ...resolved, plugins: [stdioFormatClaimsVitePluginV1(workspace), ...(resolved.plugins ?? [])] };
};
