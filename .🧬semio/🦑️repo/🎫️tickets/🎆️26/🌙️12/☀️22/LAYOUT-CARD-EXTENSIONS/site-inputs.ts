/** 🧾️ Light steps of the direct Layout site build: `session` writes the browser entry's session, `check` names every missing build input, `config` resolves the Vite configuration without bundling. */
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";

const root = resolve(import.meta.dir, "../../../../../../..");
const variant = process.env.SEMIO_SITE_VARIANT ?? "layout";
const framework = join(root, "🧰️framework"), dev = join(framework, "🛍️products/💻️os/🔨️modules/🧑‍💻dev"), catalog = process.env.SEMIO_PLUGIN_CATALOG!;
const load = (path: string): Promise<any> => import(path);
const activation = await load(join(dev, "♻️activation/🟦️.ts"));
const sessions: string = activation.playgroundSessionsRootV1(root, "release");
const command = process.argv[2];

if (command === "config") {
  const { createRequire } = await load("node:module");
  const vite = await load(createRequire(join(dev, "📦️packages/🟦️typescript/package.json")).resolve("vite"));
  process.chdir(join(dev, "📦️packages/🟦️typescript"));
  const config = await vite.resolveConfig({ configFile: join(import.meta.dir, "site-vite.ts"), configLoader: "native", base: "/", mode: "release" }, "build", "release");
  console.log(`vite configuration resolves: ${config.plugins.length} plugins, root ${config.root}`);
  process.exit(0);
}

const registry = join(framework, "🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry");
const view = await load(join(registry, "📖️catalog-view/🟦️.ts"));
const projection = view.readRequiredCatalogProjectionV1();
const playground = projection.playgrounds.find((row: any) => row.variant === variant);
if (!playground) throw Error(`The catalog has no playground "${variant}". Cause in ${join(catalog, "🩺️diagnostics.json")}; a stale channel means the component is not described yet (component.sh release), then site.sh catalog.`);

if (command === "session") {
  const session = await load(join(registry, "🎮️playground/🧭️session/🟦️.ts"));
  const rows: { path: string; text: string }[] = session.playgroundSessionPublicationV1(variant, projection);
  for (const { path, text } of rows) {
    const target = join(sessions, variant, path);
    mkdirSync(dirname(target), { recursive: true });
    writeFileSync(target, text);
  }
  writeFileSync(join(sessions, variant, ".semio-artifact.json"), JSON.stringify({ version: 1, owner: `playground-session:${variant}`, files: rows.map((row) => row.path).sort() }));
  console.log(`session ${variant}: ${session.buildPlaygroundSession(variant, projection).plugins.map((row: any) => row.pluginId).join(", ")} -> ${join(sessions, variant)}`);
} else if (command === "check") {
  const components = await load(join(dev, "🚚️distribution/🔌️components/🟦️.ts"));
  const inventory = (await load(join(root, "✏️s/🧑‍💻dev/🧩️catalog/🏗️builder/🟦️.ts"))).specificOsDevBuildInventoryV1();
  const missing: string[] = [];
  const entry = join(sessions, variant, "🎮️playground-session/🟦️.ts");
  if (!existsSync(entry)) missing.push(`session (site.sh session): ${entry}`);
  else {
    const plan = components.selectProductionBrowserComponents((await load(entry)).PLAYGROUND_SESSION, variant, playground.pluginId, [...inventory.plugins, ...inventory.extensions], "release");
    for (const component of plan.components) {
      try {
        components.productionBrowserSources(root, { ...plan, components: [component] });
      } catch (error) {
        missing.push(`component ${component.pluginId} (component.sh release): ${(error as Error).message}`);
      }
    }
    const modules: string = activation.builtPluginModulesRootIn(root, "release");
    const products = dirname(dirname(dirname(modules)));
    const { canvasRuntimeAssetSources } = await load(join(framework, "🔨️modules/🖼️canvas/📦️packages/🟦️typescript/🔌️runtime-assets/🚚️staging/🟦️.ts"));
    for (const row of canvasRuntimeAssetSources(products, "release")) if (!existsSync(row.root)) missing.push(`canvas runtime assets (site.sh assets): ${row.root}`);
    for (const [step, path] of [["support", join(modules, "🪞️vendor")], ["support", join(modules, "🧵️shard")], ["fonts", join(products, "infinite/release/fonts")]]) if (!existsSync(path!)) missing.push(`${step} (site.sh ${step}): ${path}`);
  }
  for (const line of missing) console.log(`MISSING ${line}`);
  console.log(missing.length ? `${missing.length} missing` : "all build inputs present");
  process.exit(missing.length ? 1 : 0);
} else throw Error("site-inputs.ts session|check|config");
