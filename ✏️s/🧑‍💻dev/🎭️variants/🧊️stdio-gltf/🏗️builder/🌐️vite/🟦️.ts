import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { specificOsDevBuildInventoryV1 } from "../../../../🧩️catalog/📦️packages/🟦️typescript/🏗️builder/🟦️.ts";
import { createFrameworkOsDevConfig } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/🏗️builder/🌐️vite/🟦️.ts";
import { stdioFormatClaimsVitePluginV1 } from "../../../../../🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🧭️format-claims/🌐️vite/🟦️.ts";
import contribution from "../../🧬️schema/🔣️.json" with { type: "json" };
import site from "../../🌐️site/🔣️.json" with { type: "json" };

const workspace = fileURLToPath(new URL("../../../../../..", import.meta.url));
const config = createFrameworkOsDevConfig({
  inventory: specificOsDevBuildInventoryV1(),
  site,
  brands: [],
  engines: site.engines,
  referencedAssets: true,
  browserSessionFactories: [],
  browserEntry: "/@fs/" + resolve(workspace, contribution.browserEntry).replaceAll("\\", "/"),
});

export default async (...args: Parameters<typeof config>) => {
  const resolved = await config(...args);
  return { ...resolved, plugins: [stdioFormatClaimsVitePluginV1(workspace), ...(resolved.plugins ?? [])] };
};
