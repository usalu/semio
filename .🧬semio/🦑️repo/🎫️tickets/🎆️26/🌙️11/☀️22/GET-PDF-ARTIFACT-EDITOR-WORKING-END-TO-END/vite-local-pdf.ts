import { join, resolve } from "node:path";
import { specificOsDevBuildInventoryV1 } from "../../../../../../../✏️s/🧑‍💻dev/🧩️catalog/📦️packages/🟦️typescript/🏗️builder/🟦️.ts";
import { createFrameworkOsDevConfig } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/🏗️builder/🌐️vite/🟦️.ts";
import { playgroundSessionViteAlias, readActivationReceipt } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts";
import contribution from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/📘️stdio-pdf/🧬️schema/🔣️.json" with { type: "json" };

const assets = process.env.PDF_LOCAL_ASSETS_ROOT;
if (!assets) throw new Error("An isolated PDF activation root is required");
const activationRoot = join(assets, "activation");
const owners = new Set(readActivationReceipt(activationRoot).plugins.map(row => row.pluginId));
const inventory = specificOsDevBuildInventoryV1();
const configure = createFrameworkOsDevConfig({
  inventory: { ...inventory, plugins: inventory.plugins.filter(row => owners.has(row.pluginId)), extensions: inventory.extensions.filter(row => owners.has(row.pluginId)), browserHost: () => ({ moduleRoot: join(assets, "modules"), activationRoot, extensionsRoot: join(assets, "extensions") }) },
  brands: [], browserSessionFactories: [], browserEntry: "/@fs/" + resolve(contribution.browserEntry).replaceAll("\\", "/"),
});

export default async function localPdfConfig(input: Parameters<typeof configure>[0]) {
  const config = await configure(input);
  const sessions = process.env.PDF_LOCAL_SESSIONS_ROOT;
  if (!sessions) return config;
  const session = playgroundSessionViteAlias(sessions, "stdio-pdf-1-7");
  const aliases = config.resolve?.alias;
  const registrations = Array.isArray(aliases) ? aliases : Object.entries(aliases ?? {}).map(([find, replacement]) => ({ find, replacement }));
  return { ...config, resolve: { ...config.resolve, alias: [session, ...registrations.filter(entry => entry.find !== session.find)] } };
}
