import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./🔣️.json";
import contribution from "../../🧬️schema/🔣️.json";
import { parseDevContribution, selectVariantPluginsV1 } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧩️contribution/🧬️schema/🟦️.ts";

const declared = contribution.components;

test("component replacement is exclusive to its owner app variants", () => {
  const parsed = parseDevContribution(contribution).components!;
  using db = new Database(":memory:");
  const expected = db.query(`SELECT ?1='app' AND ?2=?3 AND EXISTS(SELECT 1 FROM json_each(?4) WHERE value=?5 AND json_extract(?6, '$[' || key || ']')=?7) AS selected`);
  for (const row of fixture.cases) {
    const oracle = expected.get(row.scope,row.plugin,parsed.plugins[0]!.pluginId,JSON.stringify(parsed.variants),row.variant,JSON.stringify(parsed.apps),row.app) as {selected:number};
    const result = selectVariantPluginsV1(parsed,row);
    expect(Boolean(oracle.selected)).toBe(row.alternate);
    expect(result.map(plugin => plugin.pluginId)).toEqual(row.alternate ? parsed.plugins.map(plugin => plugin.pluginId) : []);
  }
});

test("component identity and package are closed", () => {
  const [first, ...rest] = declared.plugins;
  for (const change of [
    {componentPackageId: "semio:other"},
    {alternatePackage: first!.productionPackage},
    {outputName: "other.wasm"},
    {manifest: "../outside/Cargo.toml"},
    {unexpected: true},
  ]) expect(() => parseDevContribution({...contribution,components:{...declared,plugins:[{...first,...change},...rest]}})).toThrow();
  for (const change of [{variants: [declared.variants[0], declared.variants[0]]}, {apps: declared.apps.slice(1)}, {unexpected: true}])
    expect(() => parseDevContribution({...contribution,components:{...declared,...change}})).toThrow();
});

test("captured plan replaces exactly one production package per declared plugin", async () => {
  const { substituteVariantPlanV1 } = await import("../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🧩️prototype/🟦️.ts");
  for (const profile of ["prototype", "release"]) for (const alternative of declared.plugins) {
    const plan = { version: 1 as const, passes: [{ id: "p", manifest: "/repo/hub/Cargo.toml", target: "wasm32-wasip2", profile, packages: [{name: alternative.productionPackage, manifest: "/repo/owner/Cargo.toml"}, {name: "other", manifest: "/repo/other/Cargo.toml"}] }] };
    const replaced = substituteVariantPlanV1(plan, alternative, "/repo/alternate/Cargo.toml");
    using db = new Database(":memory:");
    const expected = db.query(`SELECT CASE WHEN value=?1 THEN ?2 ELSE value END AS name FROM json_each(?3) ORDER BY key`).all(alternative.productionPackage,alternative.alternatePackage,JSON.stringify(plan.passes[0]!.packages.map(row=>row.name))) as {name:string}[];
    expect(replaced.passes[0]!.packages.map(row=>row.name)).toEqual(expected.map(row=>row.name));
    expect(replaced.passes[0]!.packages[0]!.manifest).toBe("/repo/alternate/Cargo.toml");
    expect(plan.passes[0]!.packages[0]!.name).toBe(alternative.productionPackage);
    expect(() => substituteVariantPlanV1({...plan,passes:[]},alternative,"/repo/alternate/Cargo.toml")).toThrow();
    expect(() => substituteVariantPlanV1({...plan,passes:[...plan.passes,...plan.passes]},alternative,"/repo/alternate/Cargo.toml")).toThrow();
    expect(() => substituteVariantPlanV1(plan,alternative,"relative/Cargo.toml")).toThrow();
  }
});

test("captured request admits only the exact owner and app, in prototype and release", async () => {
  const { variantPluginsForPlaygroundV1, variantPluginsFromCatalogV1 } = await import("../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🧩️prototype/📋️selection.ts");
  const request = {variant:"stdio-xlsx",profile:"prototype"};
  const row = {variant:request.variant,pluginId:"stdio-office",app:"s.stdio.xlsx@ecma-376/*#editor",devContribution:"✏️s/🧑‍💻dev/🎭️variants/📕️stdio-xlsx/🧬️schema/🔣️.json"};
  for (const profile of ["prototype","release"]) expect(variantPluginsForPlaygroundV1(process.cwd(),{...request,profile},[row]).map(plugin=>plugin.alternatePackage)).toEqual(declared.plugins.map(plugin=>plugin.alternatePackage));
  expect(variantPluginsForPlaygroundV1(process.cwd(),{...request,sourceCutComponent:"stdio-office"},[row])).toEqual([]);
  expect(() => variantPluginsForPlaygroundV1(process.cwd(),request,[{...row,app:"other"}])).toThrow();
  expect(() => variantPluginsForPlaygroundV1(process.cwd(),request,[row,row])).toThrow();
  expect(() => variantPluginsFromCatalogV1(process.cwd(),request,"/outside-captured-cut")).toThrow();
});

test("source admission preserves exact package, runtime identity and declared dependencies", async () => {
  const { componentStageTargetV1 } = await import("../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🧩️component-stage/🟦️.ts");
  for (const selected of parseDevContribution(contribution).components!.plugins) {
    expect(() => componentStageTargetV1(process.cwd(),selected.manifest)).toThrow();
    const target = componentStageTargetV1(process.cwd(),selected.manifest,selected);
    expect(target.pluginId).toBe(selected.pluginId);
    expect(target.packageId).toBe(selected.componentPackageId);
    expect(target.packageName).toBe(selected.alternatePackage);
    expect(target.wasmOut).toBe(selected.outputName);
    expect(target.dependsOn).toEqual([...selected.dependencies]);
    expect(() => componentStageTargetV1(process.cwd(),selected.manifest,{...selected,alternatePackage:"wrong"})).toThrow();
    expect(() => componentStageTargetV1(process.cwd(),selected.manifest,{...selected,dependencies:[...selected.dependencies,"undeclared"]})).toThrow();
  }
});
