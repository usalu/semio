import { omittedEnginesV1 } from "../../⚙️engine/🧭️omission/🟦️.ts";
import { parseBrowserSessionFactoriesV1, type BrowserSessionFactoryContributionV1 } from "../../⚙️engine/🧭️selection/🟦️.ts";
import { parseDevLocalHubProviderV1, type DevLocalHubProviderV1 } from "../../🚀️local-hub/🧬️schema/🟦️.ts";

/** 🧩️ One plugin's component that an application's variants build in place of the production component, with the plugin dependencies it really needs. */
export type DevVariantPluginV1 = { readonly pluginId: string; readonly componentPackageId: string; readonly productionPackage: string; readonly alternatePackage: string; readonly manifest: string; readonly outputName: string; readonly dependencies: readonly string[] };
/** 🧬️ The components of an application's variants, in every build profile: the application's plugin first, then the replaced dependencies. */
export type DevVariantComponentsV1 = { readonly version: 1; readonly variants: readonly string[]; readonly apps: readonly string[]; readonly plugins: readonly DevVariantPluginV1[] };

/** 🧩️ An application's explicit development entry points and service provider. */
export type DevContribution = { readonly ownerRoot: string; readonly viteConfig: string; readonly releaseViteConfig?: string; readonly browserEntry: string; readonly site?: string; readonly engines?: readonly string[]; readonly omitUndeclaredGraph?: boolean; readonly components?: DevVariantComponentsV1; readonly browserSessionFactories?: readonly BrowserSessionFactoryContributionV1[]; readonly localHub?: DevLocalHubProviderV1 };

/** 📍️ Accepts canonical workspace paths without platform-specific escape syntax. */
export function ownedDevPath(value: unknown): string {
  if (typeof value !== "string" || !value || value !== value.normalize("NFC") || /^[A-Za-z]:/.test(value) || /[\\\x00-\x1f]/.test(value) || value.split("/").some((part) => !part || part === "." || part === "..")) throw new Error("Invalid development owner path");
  return value;
}

const closed = (value: unknown, keys: readonly string[]): Record<string, unknown> => {
  if (!value || typeof value !== "object" || Array.isArray(value)) throw new Error("Invalid variant component");
  if (Object.keys(value).some((key) => !keys.includes(key))) throw new Error("Unknown variant component field");
  return value as Record<string, unknown>;
};
const text = (row: Record<string, unknown>, key: string, pattern: RegExp): string => {
  const value = row[key];
  if (typeof value !== "string" || !pattern.test(value)) throw new Error(`Invalid variant component ${key}`);
  return value;
};
const names = (row: Record<string, unknown>, key: string, minimum = 1): readonly string[] => {
  const value = row[key];
  if (!Array.isArray(value) || value.length < minimum || value.some((item) => typeof item !== "string" || !item) || new Set(value).size !== value.length) throw new Error(`Invalid variant component ${key}`);
  return Object.freeze([...value]);
};

/** 🔍️ Validates one closed component declaration of one plugin before a build can substitute its crate. */
export function parseDevVariantPluginV1(value: unknown): DevVariantPluginV1 {
  const row = closed(value, ["pluginId", "componentPackageId", "productionPackage", "alternatePackage", "manifest", "outputName", "dependencies"]);
  const manifest = ownedDevPath(row.manifest);
  if (!/(?:^|\/)Cargo\.toml$/.test(manifest)) throw new Error("Invalid variant component manifest");
  const pluginId = text(row, "pluginId", /^[a-z][a-z0-9-]*$/);
  const componentPackageId = text(row, "componentPackageId", /^semio:[a-z][a-z0-9-]*$/);
  if (componentPackageId !== `semio:${pluginId}`) throw new Error("Variant component package ID must match its plugin ID");
  const productionPackage = text(row, "productionPackage", /^[a-z][a-z0-9_-]*$/);
  const alternatePackage = text(row, "alternatePackage", /^[a-z][a-z0-9_-]*$/);
  if (productionPackage === alternatePackage) throw new Error("Distinct variant component packages required");
  const outputName = text(row, "outputName", /^[a-z][a-z0-9_]*\.wasm$/);
  if (outputName !== `${alternatePackage.replaceAll("-", "_")}.wasm`) throw new Error("Variant output name must match its alternate Cargo package");
  const dependencies = names(row, "dependencies", 0);
  if (dependencies.includes(pluginId)) throw new Error("Variant component cannot depend on itself");
  return Object.freeze({ pluginId, componentPackageId, productionPackage, alternatePackage, manifest, outputName, dependencies });
}

/** 🧪️ Validates the whole declaration: every listed dependency component is reached from the application's plugin. */
export function parseDevVariantComponentsV1(value: unknown): DevVariantComponentsV1 {
  const row = closed(value, ["version", "variants", "apps", "plugins"]);
  if (row.version !== 1) throw new Error("Invalid variant component version");
  const variants = names(row, "variants"), apps = names(row, "apps");
  if (variants.length !== apps.length) throw new Error("Each variant requires an exact application");
  if (!Array.isArray(row.plugins) || !row.plugins.length) throw new Error("Invalid variant component plugins");
  const plugins = Object.freeze(row.plugins.map(parseDevVariantPluginV1));
  if (new Set(plugins.map((plugin) => plugin.pluginId)).size !== plugins.length) throw new Error("Repeated variant component plugin");
  const reached = new Set([plugins[0]!.pluginId]);
  for (const id of reached) for (const dependency of plugins.find((plugin) => plugin.pluginId === id)?.dependencies ?? []) reached.add(dependency);
  if (plugins.some((plugin) => !reached.has(plugin.pluginId))) throw new Error("Variant component lists a plugin it does not need");
  return Object.freeze({ version: 1, variants, apps, plugins });
}

/** 🧷️ A declared plugin component as selected for a variant: the application's plugin carries its exact apps, a replaced dependency none. */
export type SelectedVariantPluginV1 = DevVariantPluginV1 & Readonly<{ variants: readonly string[]; apps: readonly string[] }>;

/** 🎯️ The declared plugin components of exactly this app and variant, in every build profile; none for every other request. */
export function selectVariantPluginsV1(value: unknown, request: Readonly<{scope:string;plugin:string;variant:string;app:string}>): readonly SelectedVariantPluginV1[] {
  const declared = parseDevVariantComponentsV1(value), variant = declared.variants.indexOf(request.variant);
  return request.scope === "app" && request.plugin === declared.plugins[0]!.pluginId && variant >= 0 && declared.apps[variant] === request.app ? Object.freeze(declared.plugins.map((plugin, index) => Object.freeze({ ...plugin, variants: declared.variants, apps: index ? [] : declared.apps }))) : [];
}

/** 🧬️ Validates contributions before a build, browser entry, or provider can be selected. */
export function parseDevContribution(value: unknown): DevContribution {
  if (!value || typeof value !== "object" || Array.isArray(value)) throw new Error("Invalid development contribution");
  const row = value as Record<string, unknown>;
  if (Object.keys(row).some((key) => !["ownerRoot", "viteConfig", "releaseViteConfig", "browserEntry", "site", "components", "localHub", "browserSessionFactories", "engines", "omitUndeclaredGraph"].includes(key))) throw new Error("Unknown development contribution field");
  const ownerRoot = ownedDevPath(row.ownerRoot), viteConfig = ownedDevPath(row.viteConfig), browserEntry = ownedDevPath(row.browserEntry);
  const releaseViteConfig = row.releaseViteConfig === undefined ? undefined : ownedDevPath(row.releaseViteConfig);
  const site = row.site === undefined ? undefined : ownedDevPath(row.site);
  if (row.omitUndeclaredGraph !== undefined && typeof row.omitUndeclaredGraph !== "boolean") throw new Error("Invalid Graph omission policy");
  const engines = row.engines;
  if (engines !== undefined && (!Array.isArray(engines) || engines.some(engine => typeof engine !== "string") || new Set(engines).size !== engines.length)) throw new Error("Invalid development engines");
  if (engines !== undefined) omittedEnginesV1(engines as string[]);
  if (![viteConfig, browserEntry, ...(releaseViteConfig === undefined ? [] : [releaseViteConfig]), ...(site === undefined ? [] : [site])].every((path) => path.startsWith(ownerRoot + "/"))) throw new Error("Development entry escapes its owner");
  return { ownerRoot, viteConfig, browserEntry, ...(releaseViteConfig === undefined ? {} : { releaseViteConfig }), ...(site === undefined ? {} : { site }), ...(engines === undefined ? {} : { engines: Object.freeze([...(engines as string[])]) }), ...(row.omitUndeclaredGraph === undefined ? {} : { omitUndeclaredGraph: row.omitUndeclaredGraph as boolean }), ...(row.components === undefined ? {} : { components: parseDevVariantComponentsV1(row.components) }), ...(row.browserSessionFactories === undefined ? {} : { browserSessionFactories: parseBrowserSessionFactoriesV1(row.browserSessionFactories) }), ...(row.localHub === undefined ? {} : { localHub: parseDevLocalHubProviderV1(row.localHub) }) };
}

