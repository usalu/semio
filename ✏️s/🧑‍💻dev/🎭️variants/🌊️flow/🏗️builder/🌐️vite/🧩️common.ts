import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { specificOsDevBuildInventoryV1 } from "../../../../🧩️catalog/📦️packages/🟦️typescript/🏗️builder/🟦️.ts";
import type { createFrameworkOsDevConfig } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📦️release.ts";
import {stdioFormatClaimsVitePluginV1} from "../../../../../🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🧭️format-claims/🌐️vite/🟦️.ts";
import site from "../../🌐️site/🔣️.json" with { type: "json" };
import contribution from "../../🧬️schema/🔣️.json" with { type: "json" };

const workspace = fileURLToPath(new URL("../../../../../..", import.meta.url));
export function createFlowViteConfig(create: typeof createFrameworkOsDevConfig) {
const config = create({
  inventory: specificOsDevBuildInventoryV1(),
  brands: [],
  browserSessionFactories: contribution.browserSessionFactories,
  browserEntry: "/@fs/" + resolve(workspace, contribution.browserEntry).replaceAll("\\", "/"),
});

return async (...args: Parameters<typeof config>) => {
  const resolved = await config(...args);
  return { ...resolved, ...(args[0].command === "build" && site.releaseAssets && process.env.SEMIO_STATIC_SITE !== "1" ? { base: "./" } : {}), plugins: [stdioFormatClaimsVitePluginV1(workspace), ...(resolved.plugins ?? [])] };
};
}
