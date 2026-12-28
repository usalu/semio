import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { specificOsDevBuildInventoryV1 } from "../../../../🧩️catalog/📦️packages/🟦️typescript/🏗️builder/🟦️.ts";
import { createFrameworkOsDevConfig } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📦️release.ts";
import {stdioFormatClaimsVitePluginV1} from "../../../../../🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🧭️format-claims/🌐️vite/🟦️.ts";
import site from "../../🌐️site/🔣️.json" with { type: "json" };
import contribution from "../../🧬️schema/🔣️.json" with { type: "json" };

const workspace = fileURLToPath(new URL("../../../../../..", import.meta.url));

/** 🏗️ Builds the BIM configuration with the caller’s serve or release owner. */
export function createBimDevConfigV1(create: typeof createFrameworkOsDevConfig = createFrameworkOsDevConfig) {
const config = create({
  inventory: specificOsDevBuildInventoryV1(),
  brands: [],
  site,
  browserSessionFactories: contribution.browserSessionFactories,
  browserEntry: "/@fs/" + resolve(workspace, contribution.browserEntry).replaceAll("\\", "/"),
});

return async (...args: Parameters<typeof config>) => {
  const resolved = await config(...args);
  return { ...resolved, plugins: [stdioFormatClaimsVitePluginV1(workspace), ...(resolved.plugins ?? [])] };
};
}

export default createBimDevConfigV1();
