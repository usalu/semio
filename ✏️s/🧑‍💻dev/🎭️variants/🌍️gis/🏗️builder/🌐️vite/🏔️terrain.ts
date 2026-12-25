import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { createFrameworkOsDevConfig } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/🏗️builder/🌐️vite/🟦️.ts";
import { specificOsDevBuildInventoryV1 } from "../../../../🧩️catalog/📦️packages/🟦️typescript/🏗️builder/🟦️.ts";
import contribution from "../../🧬️schema/🏔️terrain.json" with { type: "json" };

const workspace = fileURLToPath(new URL("../../../../../..", import.meta.url));
export default createFrameworkOsDevConfig({ engines: ["surface", "graph"], inventory: specificOsDevBuildInventoryV1(), brands: [], browserSessionFactories: [], browserEntry: "/@fs/" + resolve(workspace, contribution.browserEntry).replaceAll("\\", "/") });
