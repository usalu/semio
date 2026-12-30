/** 🗜️ Stages freshly built component modules with the clone's own copier, which gzips core modules: `bun copy-modules.ts <site> <pluginId>=<moduleDir>...`. */
import { resolve } from "node:path";
const clone = resolve(import.meta.dirname, ".."), plugin = `${clone}/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`;
const { copyBrowserArtifacts } = await import(`${plugin}/🌐️browser-bundle/📦️distribution/🟦️.ts`);
const { discoverPluginBuildTargets } = await import(`${plugin}/📇️registry/🔎️discovery/🟦️.ts`);
const { componentModuleOwnerV1 } = await import(`${plugin}/📇️registry/📦️deployment/📋️data/🟦️.ts`);
const { PREVIEW2_VENDOR_RELATIVE } = await import(`${plugin}/🌐️browser-bundle/🕸️imports/🟦️.ts`);
const [site, ...rows] = process.argv.slice(2), targets = discoverPluginBuildTargets(clone);
const sources = rows.map((row) => {
  const [id, root] = row.split("=") as [string, string], target = targets.find((entry: any) => entry.pluginId === id);
  return { destination: `${target.role === "extension" ? "🧩️extension-modules" : "🔌️plugin-modules"}/${target.directoryName}`, root, owner: componentModuleOwnerV1(target.cratePath), shimDirectory: `🔌️plugin-modules/${PREVIEW2_VENDOR_RELATIVE}` };
});
console.log(await copyBrowserArtifacts(site!, sources, { gzipComponentCores: true }), "module files staged");
