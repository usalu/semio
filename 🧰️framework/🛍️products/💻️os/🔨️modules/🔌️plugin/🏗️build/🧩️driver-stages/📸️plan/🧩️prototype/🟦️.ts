import { isAbsolute, resolve } from "node:path";

type Package = Readonly<{name:string; manifest:string}>;
type Pass = Readonly<{manifest:string; target:string; profile:string; packages:readonly Package[]}>;
type Selection = Readonly<{productionPackage:string; alternatePackage:string}>;

/** 🧩️ Replaces the single original package while preserving its source plan and pass. */
export function substitutePrototypePlanV1<T extends Readonly<{passes:readonly Pass[]}>>(plan:T, component:Selection, manifest:string):T {
  if (!isAbsolute(manifest) || resolve(manifest) !== manifest || component.productionPackage === component.alternatePackage) throw Error("Exact prototype package path required");
  const packages = plan.passes.flatMap(pass => pass.packages);
  if (packages.filter(row => row.name === component.productionPackage).length !== 1 || packages.some(row => row.name === component.alternatePackage || row.manifest === manifest)) throw Error("Unique original prototype package required");
  const passes = plan.passes.map(pass => ({...pass, packages: pass.packages.map(row => row.name === component.productionPackage ? {name:component.alternatePackage,manifest} : row)}));
  return {...plan,passes} as T;
}
