import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./🔣️.json";
import contribution from "../../🧬️schema/🔣️.json";
import { parseDevContribution, selectPrototypeComponentV1 } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧩️contribution/🧬️schema/🟦️.ts";

test("prototype replacement is exclusive to its owner app variants", () => {
  const parsed = parseDevContribution(contribution);
  using db = new Database(":memory:");
  const expected = db.query(`SELECT ?1='prototype' AND ?2='app' AND ?3=?4 AND EXISTS(SELECT 1 FROM json_each(?5) WHERE value=?6 AND json_extract(?7, '$[' || key || ']')=?8) AS selected`);
  for (const row of fixture.cases) {
    const oracle = expected.get(row.mode,row.scope,row.plugin,parsed.prototypeComponent!.pluginId,JSON.stringify(parsed.prototypeComponent!.variants),row.variant,JSON.stringify(parsed.prototypeComponent!.apps),row.app) as {selected:number};
    const result = selectPrototypeComponentV1(parsed.prototypeComponent!,row);
    expect(Boolean(oracle.selected)).toBe(row.alternate);
    expect(result !== undefined).toBe(row.alternate);
    if (result) expect(result.componentPackageId).toBe("semio:stdio-office");
  }
});

test("prototype component identity and package are closed", () => {
  for (const change of [
    {componentPackageId: "semio:other"},
    {alternatePackage: contribution.prototypeComponent.productionPackage},
    {outputName: "other.wasm"},
    {manifest: "../outside/Cargo.toml"},
    {variants: ["stdio-xlsx", "stdio-xlsx"]},
    {apps: contribution.prototypeComponent.apps.slice(1)},
    {unexpected: true},
  ]) expect(() => parseDevContribution({...contribution,prototypeComponent:{...contribution.prototypeComponent,...change}})).toThrow();
});

test("captured plan replaces exactly one production package", async () => {
  const { substitutePrototypePlanV1 } = await import("../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🧩️prototype/🟦️.ts");
  const alternative = parseDevContribution(contribution).prototypeComponent!;
  const plan = { version: 1 as const, passes: [{ id: "p", manifest: "/repo/hub/Cargo.toml", target: "wasm32-wasip2", profile: "prototype", packages: [{name: alternative.productionPackage, manifest: "/repo/office/Cargo.toml"}, {name: "stdio", manifest: "/repo/stdio/Cargo.toml"}] }] };
  const replaced = substitutePrototypePlanV1(plan, alternative, "/repo/alternate/Cargo.toml");
  using db = new Database(":memory:");
  const expected = db.query(`SELECT CASE WHEN value=?1 THEN ?2 ELSE value END AS name FROM json_each(?3) ORDER BY key`).all(alternative.productionPackage,alternative.alternatePackage,JSON.stringify(plan.passes[0].packages.map(row=>row.name))) as {name:string}[];
  expect(replaced.passes[0].packages.map(row=>row.name)).toEqual(expected.map(row=>row.name));
  expect(replaced.passes[0].packages[0].manifest).toBe("/repo/alternate/Cargo.toml");
  expect(plan.passes[0].packages[0].name).toBe(alternative.productionPackage);
  expect(() => substitutePrototypePlanV1({...plan,passes:[]},alternative,"/repo/alternate/Cargo.toml")).toThrow();
  expect(() => substitutePrototypePlanV1({...plan,passes:[...plan.passes,...plan.passes]},alternative,"/repo/alternate/Cargo.toml")).toThrow();
  expect(() => substitutePrototypePlanV1(plan,alternative,"relative/Cargo.toml")).toThrow();
});

test("captured request admits only the exact owner and app", async () => {
  const { prototypeSelectionForPlaygroundV1, prototypeSelectionFromCatalogV1 } = await import("../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🧩️prototype/📋️selection.ts");
  const request = {variant:"stdio-xlsx",profile:"prototype"};
  const row = {variant:request.variant,pluginId:"stdio-office",app:"s.stdio.xlsx@ecma-376/*#editor",devContribution:"✏️s/🧑‍💻dev/🎭️variants/📕️stdio-xlsx/🧬️schema/🔣️.json"};
  expect(prototypeSelectionForPlaygroundV1(process.cwd(),request,[row])?.alternatePackage).toBe(contribution.prototypeComponent.alternatePackage);
  expect(prototypeSelectionForPlaygroundV1(process.cwd(),{...request,profile:"release"},[row])).toBeUndefined();
  expect(prototypeSelectionForPlaygroundV1(process.cwd(),{...request,sourceCutComponent:"stdio-office"},[row])).toBeUndefined();
  expect(() => prototypeSelectionForPlaygroundV1(process.cwd(),request,[{...row,app:"other"}])).toThrow();
  expect(() => prototypeSelectionForPlaygroundV1(process.cwd(),request,[row,row])).toThrow();
  expect(() => prototypeSelectionFromCatalogV1(process.cwd(),request,"/outside-captured-cut")).toThrow();
});

test("prototype source admission preserves exact package and runtime identity", async () => {
  const { componentStageTargetV1 } = await import("../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🧩️component-stage/🟦️.ts");
  const selected = parseDevContribution(contribution).prototypeComponent!;
  expect(() => componentStageTargetV1(process.cwd(),selected.manifest)).toThrow();
  const target = componentStageTargetV1(process.cwd(),selected.manifest,selected);
  expect(target.pluginId).toBe(selected.pluginId);
  expect(target.packageId).toBe(selected.componentPackageId);
  expect(target.packageName).toBe(selected.alternatePackage);
  expect(target.wasmOut).toBe(selected.outputName);
  expect(() => componentStageTargetV1(process.cwd(),selected.manifest,{...selected,alternatePackage:"wrong"})).toThrow();
});
