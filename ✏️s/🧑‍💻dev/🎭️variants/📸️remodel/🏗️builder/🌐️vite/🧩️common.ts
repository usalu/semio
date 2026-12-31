import { specificOsDevBuildInventoryV1 } from "../../../../🧩️catalog/📦️packages/🟦️typescript/🏗️builder/🟦️.ts";
import { catalogBuildInventoryV1, readSessionCatalogProjectionV1 } from "@semio-tech/plugin-registry/catalog-view";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import contribution from "../../🧬️schema/🔣️.json" with { type: "json" };
import type { createFrameworkOsDevConfig } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📦️release.ts";

const workspace = fileURLToPath(new URL("../../../../../..", import.meta.url));
/** 🧩️ The shared Remodel inventory and browser entry for development and release. */
export function createRemodelViteConfig(create: typeof createFrameworkOsDevConfig) {
  const inventory = specificOsDevBuildInventoryV1();
  return create({
    inventory,
    localInventory: root => ({ ...inventory, ...catalogBuildInventoryV1(readSessionCatalogProjectionV1(root)) }),
    localCatalogModule: resolve(workspace, contribution.ownerRoot, "🧩️session-catalog/🌐️local.ts"),
    brands: [],
    browserSessionFactories: contribution.browserSessionFactories,
    browserEntry: "/@fs/" + resolve(workspace, contribution.browserEntry).replaceAll("\\", "/"),
  });
}
