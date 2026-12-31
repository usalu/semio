import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { specificOsDevBuildInventoryV1 } from "../../../../🧩️catalog/📦️packages/🟦️typescript/🏗️builder/🟦️.ts";
import type { createFrameworkOsDevConfig } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📦️release.ts";
import contribution from "../../🧬️schema/🔣️.json" with { type: "json" };

const workspace = fileURLToPath(new URL("../../../../../..", import.meta.url));

/** 🏗️ Builds the Energy configuration with its caller's serve or release owner. */
export function createEnergyDevConfigV1(create: typeof createFrameworkOsDevConfig) {
  return create({ inventory: specificOsDevBuildInventoryV1(), brands: [], browserSessionFactories: contribution.browserSessionFactories, browserEntry: "/@fs/" + resolve(workspace, contribution.browserEntry).replaceAll("\\", "/") });
}
