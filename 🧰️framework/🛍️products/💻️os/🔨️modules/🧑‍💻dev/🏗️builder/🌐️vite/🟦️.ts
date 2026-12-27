/** 🌐️ The serve-capable configuration supplies its activation owner to the shared builder. */
import { createFrameworkOsDevConfig as createSharedConfig } from "./📦️release.ts";
import { semioActivationVitePlugin } from "../../🔌️vite-plugins/🚀️activation-vite-plugin/🟦️.ts";
export { frameworkOsViteServeAllowV1 } from "./📦️release.ts";
export type { FrameworkOsDevBuildInventoryV1 } from "./📦️release.ts";
/** 🏗️ Supplies the existing activation plugin for every development serve. */
export function createFrameworkOsDevConfig(options: Omit<Parameters<typeof createSharedConfig>[0], "activationVitePlugin">) {
  return createSharedConfig({ ...options, activationVitePlugin: semioActivationVitePlugin });
}
export default createFrameworkOsDevConfig({ inventory: { plugins: [], extensions: [], playgrounds: [], moduleDirectories: [], assetProviders: [] }, brands: [], browserSessionFactories: [], browserEntry: "/🚀️entry/🟦️.ts" });
