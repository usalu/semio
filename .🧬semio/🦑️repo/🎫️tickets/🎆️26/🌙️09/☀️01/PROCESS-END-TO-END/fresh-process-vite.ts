import { isAbsolute, join, resolve } from "node:path";
import { specificOsDevBuildInventoryV1 } from "../../../../../../../✏️s/🧑‍💻dev/🧩️catalog/🏗️builder/🟦️.ts";
import { createFrameworkOsDevConfig } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/🟦️.ts";
import { playgroundSessionViteAlias } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts";
import contribution from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🏭️process/🧬️schema/🔣️.json" with { type: "json" };

const products = process.env.SEMIO_PROCESS_PREPARED_PRODUCTS;
if (!products || !isAbsolute(products)) throw Error("An absolute prepared browser products path is required");
const activationProducts = process.env.SEMIO_PROCESS_ACTIVATION_PRODUCTS ?? products;
if (!isAbsolute(activationProducts)) throw Error("An absolute Process activation products path is required");
const runtime = join(activationProducts, "runtime", "react", "process3d");
const browserHost = () => ({ moduleRoot: join(products, "modules"), activationRoot: join(runtime, "activation"), extensionsRoot: join(runtime, "extensions") });
const configure = createFrameworkOsDevConfig({
  inventory: { ...specificOsDevBuildInventoryV1(), browserHost },
  brands: [],
  browserSessionFactories: [],
  browserEntry: "/@fs/" + resolve(contribution.browserEntry).replaceAll("\\", "/"),
});

export default async (environment: { command: "build" | "serve"; mode: string }) => {
  if (environment.command !== "serve") throw Error("Prepared Process browser products are available for development serving");
  const config = await configure(environment);
  const session = playgroundSessionViteAlias(join(activationProducts, "sessions"), "process3d");
  const existing = config.resolve?.alias;
  if (!Array.isArray(existing)) throw Error("Expected the repository Vite alias list");
  return { ...config, resolve: { ...config.resolve, alias: [session, ...existing.filter(alias => alias.find !== session.find)] } };
};
