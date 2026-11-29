import { join, resolve } from "node:path";
import { specificOsDevBuildInventoryV1 } from "../../../../../../../✏️s/🧑‍💻dev/🧩️catalog/📦️packages/🟦️typescript/🏗️builder/🟦️.ts";
import { createFrameworkOsDevConfig } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/🏗️builder/🌐️vite/🟦️.ts";
import { playgroundSessionViteAlias, readActivationReceipt } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts";
import contribution from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🌍️gis/🧬️schema/🔣️.json" with { type: "json" };

/** 🪐️ Runs the normal s browser entry against the independently verified prototype files. */
const assets = process.env.PDF_CONNECTED_ASSETS_ROOT;
if (!assets) throw new Error("An isolated connected activation root is required");
const activationRoot = join(assets, "activation");
const owners = new Set(readActivationReceipt(activationRoot).plugins.map(row => row.pluginId));
const inventory = specificOsDevBuildInventoryV1();
const configure = createFrameworkOsDevConfig({
  inventory: {
    ...inventory,
    plugins: inventory.plugins.filter(row => owners.has(row.pluginId)),
    extensions: inventory.extensions.filter(row => owners.has(row.pluginId)),
    browserHost: () => ({ moduleRoot: join(assets, "modules"), activationRoot, extensionsRoot: join(assets, "extensions") }),
  },
  brands: [],
  browserEntry: "/@fs/" + resolve(contribution.browserEntry).replaceAll("\\", "/"),
  browserSessionFactories: contribution.browserSessionFactories,
});

export default async function connectedConfig(input: Parameters<typeof configure>[0]) {
  const config = await configure(input);
  const session = playgroundSessionViteAlias(join(assets!, "sessions"), "s");
  const aliases = config.resolve?.alias;
  const registrations = Array.isArray(aliases) ? aliases : Object.entries(aliases ?? {}).map(([find, replacement]) => ({ find, replacement }));
  return { ...config, resolve: { ...config.resolve, alias: [session, ...registrations.filter(entry => entry.find !== session.find)] } };
}
