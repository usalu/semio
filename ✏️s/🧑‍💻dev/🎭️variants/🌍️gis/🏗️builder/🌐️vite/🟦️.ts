import { specificOsDevBuildInventoryV1 } from "../../../../🧩️catalog/📦️packages/🟦️typescript/🏗️builder/🟦️.ts";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { createFrameworkOsDevConfig } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/🏗️builder/🌐️vite/🟦️.ts";
import contribution from "../../🧬️schema/🔣️.json" with { type: "json" };
import scopedEntry from "../../🧬️schema/📕️xlsx-entry.json" with { type: "json" };
const workspace = fileURLToPath(new URL("../../../../../..", import.meta.url));
export default createFrameworkOsDevConfig({ engines: ["surface", "graph"], inventory: specificOsDevBuildInventoryV1(), brands: [], browserSessionFactories: contribution.browserSessionFactories, browserEntry: "/@fs/" + resolve(workspace, contribution.browserEntry).replaceAll("\\", "/"), scopedBrowserEntry: {...scopedEntry,browserEntry:"/@fs/"+resolve(workspace,scopedEntry.browserEntry).replaceAll("\\","/")} });
