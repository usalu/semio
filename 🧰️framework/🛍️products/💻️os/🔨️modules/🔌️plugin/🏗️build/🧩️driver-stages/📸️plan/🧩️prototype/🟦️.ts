import { isAbsolute, join, resolve } from "node:path";

type Package = Readonly<{name:string; manifest:string}>;
type Pass = Readonly<{manifest:string; target:string; profile:string; packages:readonly Package[]}>;
type Selection = Readonly<{productionPackage:string; alternatePackage:string}>;

/** 🕸️ The catalog's dependency edges as the variant's declaration states them for the plugins it replaces. */
export function variantCatalogEntriesV1<T extends Readonly<{pluginId:string; dependsOn?:readonly string[]}>>(entries:readonly T[], declared:readonly Readonly<{pluginId:string; dependencies:readonly string[]}>[]):T[] {
  return entries.map(entry => { const own = declared.find(plugin => plugin.pluginId === entry.pluginId); return own ? {...entry, dependsOn:[...own.dependencies]} : entry; });
}

/** 🧩️ Replaces the single original package while preserving its source plan and pass. */
export function substituteVariantPlanV1<T extends Readonly<{passes:readonly Pass[]}>>(plan:T, component:Selection, manifest:string):T {
  if (!isAbsolute(manifest) || resolve(manifest) !== manifest || component.productionPackage === component.alternatePackage) throw Error("Exact variant package path required");
  const packages = plan.passes.flatMap(pass => pass.packages);
  if (packages.filter(row => row.name === component.productionPackage).length !== 1 || packages.some(row => row.name === component.alternatePackage || row.manifest === manifest)) throw Error("Unique original variant package required");
  const passes = plan.passes.map(pass => ({...pass, packages: pass.packages.map(row => row.name === component.productionPackage ? {name:component.alternatePackage,manifest} : row)}));
  return {...plan,passes} as T;
}

/** 🧩️ Replaces each selected variant package in the captured plan. */
export function substituteVariantPlansV1<T extends Readonly<{passes:readonly Pass[]}>>(plan:T, components:readonly (Selection & Readonly<{manifest:string}>)[], workspace:string):T {
  return components.reduce((current, component) => substituteVariantPlanV1(current, component, join(workspace, component.manifest)), plan);
}
