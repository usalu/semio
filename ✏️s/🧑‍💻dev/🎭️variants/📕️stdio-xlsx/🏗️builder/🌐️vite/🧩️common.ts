import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { specificOsDevBuildInventoryV1 } from "../../../../🧩️catalog/📦️packages/🟦️typescript/🏗️builder/🟦️.ts";
import type { createFrameworkOsDevConfig } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📦️release.ts";
import contribution from "../../🧬️schema/🔣️.json" with { type: "json" };
import site from "../../🌐️site/🔣️.json" with { type: "json" };

const workspace = fileURLToPath(new URL("../../../../../..", import.meta.url));

/** 📕 Shares the authored XLSX inputs between the development and release Vite configurations. */
export function createXlsxViteConfig(create: typeof createFrameworkOsDevConfig) {
  return create({
    inventory: specificOsDevBuildInventoryV1(),
    brands: [],
    browserSessionFactories: contribution.browserSessionFactories,
    engines: site.engines,
    referencedAssets: true,
    browserEntry: "/@fs/" + resolve(workspace, contribution.browserEntry).replaceAll("\\", "/"),
  });
}
