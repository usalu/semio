import { existsSync } from "node:fs";
import { join } from "node:path";
import { repositoryCachePartitionRootDataV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts";
import { frameworkOsEngineDeliveriesV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/🟦️.ts";

const workspace = join(import.meta.dirname, "../../../../../../../..");
const products = repositoryCachePartitionRootDataV1(workspace, "products");
for (const facet of ["renderer", "play"] as const)
  for (const delivery of frameworkOsEngineDeliveriesV1(products, { version: 1, mode: "prototype", facet })) {
    const absent = [".semio-artifact.json", ...delivery.files].filter(file => !existsSync(join(delivery.root, file)));
    console.log(`${facet} ${delivery.id}: ${absent.length ? "missing " + absent.join(", ") : "published"} (${delivery.root.slice(workspace.length + 1)})`);
  }
