import { parseBrowserSessionFactoriesV1, type BrowserSessionFactoryContributionV1 } from "../../⚙️engine/🧭️selection/🟦️.ts";
import { parseDevLocalHubProviderV1, type DevLocalHubProviderV1 } from "../../🚀️local-hub/🧬️schema/🟦️.ts";

/** 🧪️ A prototype component an application's variants build in place of one plugin's production component. */
export type DevPrototypeComponentV1 = { readonly version: 1; readonly pluginId: string; readonly componentPackageId: string; readonly productionPackage: string; readonly alternatePackage: string; readonly manifest: string; readonly outputName: string; readonly variants: readonly string[]; readonly apps: readonly string[] };
export type PrototypeComponentV1 = DevPrototypeComponentV1;

/** 🧩️ An application's explicit development entry points and service provider. */
export type DevContribution = { readonly ownerRoot: string; readonly viteConfig: string; readonly browserEntry: string; readonly site?: string; readonly prototypeComponent?: DevPrototypeComponentV1; readonly browserSessionFactories?: readonly BrowserSessionFactoryContributionV1[]; readonly localHub?: DevLocalHubProviderV1 };

/** 📍️ Accepts canonical workspace paths without platform-specific escape syntax. */
export function ownedDevPath(value: unknown): string {
  if (typeof value !== "string" || !value || value !== value.normalize("NFC") || /^[A-Za-z]:/.test(value) || /[\\\x00-\x1f]/.test(value) || value.split("/").some((part) => !part || part === "." || part === "..")) throw new Error("Invalid development owner path");
  return value;
}

const text = (row: Record<string, unknown>, key: string, pattern: RegExp): string => {
  const value = row[key];
  if (typeof value !== "string" || !pattern.test(value)) throw new Error(`Invalid prototype component ${key}`);
  return value;
};
const names = (row: Record<string, unknown>, key: string): readonly string[] => {
  const value = row[key];
  if (!Array.isArray(value) || !value.length || value.some((item) => typeof item !== "string" || !item) || new Set(value).size !== value.length) throw new Error(`Invalid prototype component ${key}`);
  return Object.freeze([...value]);
};

/** 🧪️ Validates one closed prototype component declaration before a build can substitute its crate. */
export function parseDevPrototypeComponentV1(value: unknown): DevPrototypeComponentV1 {
  if (!value || typeof value !== "object" || Array.isArray(value)) throw new Error("Invalid prototype component");
  const row = value as Record<string, unknown>;
  if (Object.keys(row).some((key) => !["version", "pluginId", "componentPackageId", "productionPackage", "alternatePackage", "manifest", "outputName", "variants", "apps"].includes(key))) throw new Error("Unknown prototype component field");
  if (row.version !== 1) throw new Error("Invalid prototype component version");
  const manifest = ownedDevPath(row.manifest);
  if (!/(?:^|\/)Cargo\.toml$/.test(manifest)) throw new Error("Invalid prototype component manifest");
  const pluginId = text(row, "pluginId", /^[a-z][a-z0-9-]*$/);
  const componentPackageId = text(row, "componentPackageId", /^semio:[a-z][a-z0-9-]*$/);
  if (componentPackageId !== `semio:${pluginId}`) throw new Error("Prototype package ID must match its plugin ID");
  const productionPackage = text(row, "productionPackage", /^[a-z][a-z0-9_-]*$/);
  const alternatePackage = text(row, "alternatePackage", /^[a-z][a-z0-9_-]*$/);
  if (productionPackage === alternatePackage) throw new Error("Distinct prototype component packages required");
  const outputName = text(row, "outputName", /^[a-z][a-z0-9_]*\.wasm$/);
  if (outputName !== `${alternatePackage.replaceAll("-", "_")}.wasm`) throw new Error("Prototype output name must match its alternate Cargo package");
  const variants = names(row, "variants"), apps = names(row, "apps");
  if (variants.length !== apps.length) throw new Error("Each prototype variant requires an exact application");
  return Object.freeze({ version: 1, pluginId, componentPackageId, productionPackage, alternatePackage, manifest, outputName, variants, apps });
}

/** 🎯️ Selects only the declared prototype app, variant, and plugin. */
export function selectPrototypeComponentV1(value: unknown, request: Readonly<{mode:string;scope:string;plugin:string;variant:string;app:string}>): PrototypeComponentV1 | undefined {
  const component = parsePrototypeComponentV1(value);
  const variant = component.variants.indexOf(request.variant);
  return request.mode === "prototype" && request.scope === "app" && request.plugin === component.pluginId && variant >= 0 && component.apps[variant] === request.app ? component : undefined;
}

/** 📋️ Validates the retained declaration before applying a component plan. */
export function parsePrototypeComponentV1(value: unknown): PrototypeComponentV1 { return parseDevPrototypeComponentV1(value); }

/** 🧬️ Validates contributions before a build, browser entry, or provider can be selected. */
export function parseDevContribution(value: unknown): DevContribution {
  if (!value || typeof value !== "object" || Array.isArray(value)) throw new Error("Invalid development contribution");
  const row = value as Record<string, unknown>;
  if (Object.keys(row).some((key) => !["ownerRoot", "viteConfig", "browserEntry", "site", "prototypeComponent", "localHub", "browserSessionFactories"].includes(key))) throw new Error("Unknown development contribution field");
  const ownerRoot = ownedDevPath(row.ownerRoot), viteConfig = ownedDevPath(row.viteConfig), browserEntry = ownedDevPath(row.browserEntry);
  const site = row.site === undefined ? undefined : ownedDevPath(row.site);
  if (![viteConfig, browserEntry, ...(site === undefined ? [] : [site])].every((path) => path.startsWith(ownerRoot + "/"))) throw new Error("Development entry escapes its owner");
  return { ownerRoot, viteConfig, browserEntry, ...(site === undefined ? {} : { site }), ...(row.prototypeComponent === undefined ? {} : { prototypeComponent: parseDevPrototypeComponentV1(row.prototypeComponent) }), ...(row.browserSessionFactories === undefined ? {} : { browserSessionFactories: parseBrowserSessionFactoriesV1(row.browserSessionFactories) }), ...(row.localHub === undefined ? {} : { localHub: parseDevLocalHubProviderV1(row.localHub) }) };
}

