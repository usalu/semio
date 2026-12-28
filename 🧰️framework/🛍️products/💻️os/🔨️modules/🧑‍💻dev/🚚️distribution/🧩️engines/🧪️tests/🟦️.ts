import { expect, test } from "bun:test";
import Ajv from "ajv";
import contributionSchema from "../../../🧩️contribution/🧬️schema/🔣️.json" with { type: "json" };
import { loadDevContribution } from "../../../🧩️contribution/📥️loading/🟦️.ts";
import { Database } from "bun:sqlite";
import { parseDevContribution } from "../../../🧩️contribution/🧬️schema/🟦️.ts";
import map from "../../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🌍️gis/🧬️schema/🗺️map.json" with { type: "json" };
import terrain from "../../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🌍️gis/🧬️schema/🏔️terrain.json" with { type: "json" };
import gis from "./🧫️fixtures/gis.json" with { type: "json" };
import { relative } from "node:path";
import { readFileSync } from "node:fs";
import ts from "typescript";
import { declaredEnginesV1 } from "../../../⚙️engine/🧭️omission/🟦️.ts";
import { distributionChunkName, distributionLayoutForModeV1 } from "../../🟦️.ts";
import { frameworkOsViteArtifactPathsV1 } from "../../../🏗️builder/🌐️vite/📥️artifacts/🟦️.ts";
import { frameworkOsDistributionEngineOwnersV1, frameworkOsEngineDeliveriesV1 } from "../../../🏗️builder/🌐️vite/📥️artifacts/🕸️engines/🟦️.ts";
import { distributionArtifactInputsV1, distributionGraphEngineSelectionV1, distributionEngineModulesV1, siteEngineEnvironmentV1 } from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json" with { type: "json" };

test("site engine selection reaches distribution inputs while explicit and undeclared settings remain intact", () => {
  for (const row of fixture.selections) {
    const environment = siteEngineEnvironmentV1(row.site ?? undefined, row.environment);
    expect(environment.SEMIO_SITE_ENGINES ?? null, row.id).toBe(row.selected);
    if (row.id === "flow") {
      const root = "/products", paths = frameworkOsViteArtifactPathsV1(root, "release");
      const requested = distributionArtifactInputsV1(root, "release", environment).map(input => input.path);
      const engines = frameworkOsEngineDeliveriesV1(root, { version: 1, mode: "release", facet: "distribution" });
      expect(engines.filter(engine => requested.includes(engine.request.path)).map(engine => engine.id)).toEqual(["surface", "editor", "graph"]);
      expect(requested).toContain(paths.flow);
    }
  }
});

test("a distribution build requests exactly the engines it ships", () => {
  const root = "/products", paths = frameworkOsViteArtifactPathsV1(root, "release");
  const engines = frameworkOsEngineDeliveriesV1(root, { version: 1, mode: "release", facet: "distribution" });
  for (const row of fixture.builds) {
    const requested = distributionArtifactInputsV1(root, "release", row.environment).map(input => input.path);
    expect(engines.filter(engine => requested.includes(engine.request.path)).map(engine => engine.id), row.id).toEqual(row.engines);
    expect(requested.includes(paths.flow), row.id).toBe(row.flow);
    expect(requested, row.id).toContain(paths.fonts);
  }
});

test("Graph is required exactly when selected or undeclared", () => {
 const db = new Database(":memory:");
 try {
  const engines = frameworkOsEngineDeliveriesV1("/products", {version:1,mode:"release",facet:"distribution"});
  const graph = engines.find(row => row.id === "graph")!;
  for (const row of fixture.builds) {
   const env: Readonly<Record<string, string | undefined>> = row.environment;
   const oracle = db.query("select ?1 is null or instr(',' || ?1 || ',', ',graph,') > 0 as graph").get(env.SEMIO_SITE_ENGINES ?? null) as {graph:number};
   const actual = distributionArtifactInputsV1("/products", "release", env, []).some(item => item.path === graph.request.path);
   expect(actual, row.id).toBe(Boolean(oracle.graph));
  }
 } finally { db.close(); }
});

test("the authored Lowpoly site drives both producer scope and target environment", () => {
 const site=JSON.parse(readFileSync("✏️s/🧑‍💻dev/🎭️variants/💠️lowpoly/🌐️site/🔣️.json","utf8"));
 const selection=distributionGraphEngineSelectionV1(site);
 expect(selection.selected).toEqual(["surface"]);
 expect(selection.environment).toEqual({SEMIO_SITE_ENGINES:"surface"});
 const deliveries=frameworkOsEngineDeliveriesV1("/products",{version:1,mode:"release",facet:"renderer"});
 const owners=frameworkOsDistributionEngineOwnersV1([],selection.selected);
 const inputs=distributionArtifactInputsV1("/products","release",selection.environment,[]);
 expect(deliveries.filter(row=>owners.includes(row.sourceOwner)).map(row=>row.id)).toEqual(["surface"]);
 expect(deliveries.filter(row=>inputs.some(input=>input.path===row.request.path)).map(row=>row.id)).toEqual(["surface"]);
 const general=distributionGraphEngineSelectionV1(undefined);
 expect(general.selected).toBeUndefined();expect(general.environment).toEqual({});
});

test("distribution producer graph follows the same declared engine roster", () => {
 const graph=frameworkOsEngineDeliveriesV1("/products",{version:1,mode:"release",facet:"renderer"}).find(row=>row.id==="graph")!;
 for(const row of fixture.builds){
  const selected=declaredEnginesV1(row.environment), expected=selected===undefined||selected.includes("graph");
  expect(frameworkOsDistributionEngineOwnersV1([],selected).includes(graph.sourceOwner),row.id).toBe(expected);
 }
});

test("Vite delivery selection shares descriptor policy", () => {
 const path = new URL("../../../🏗️builder/🌐️vite/📦️release.ts", import.meta.url);
 const tree = ts.createSourceFile(path.pathname, readFileSync(path, "utf8"), ts.ScriptTarget.Latest, true);
 const matches: string[] = [];
 const visit = (node: ts.Node) => {
  if (ts.isCallExpression(node) && node.expression.getText(tree) === "omittedEnginesV1") matches.push(node.arguments.map(arg => arg.getText(tree)).join(","));
  ts.forEachChild(node, visit);
 };
 visit(tree);
 expect(matches).toEqual(["declaredEnginesV1(process.env) ?? options.engines"]);
});

test("the actual Forms config leaves preview engine selection to the environment", () => {
 const path = "✏️s/🧑‍💻dev/🎭️variants/📋️forms/🏗️builder/🌐️vite/🟦️.ts";
 const tree = ts.createSourceFile(path, readFileSync(path, "utf8"), ts.ScriptTarget.Latest, true);
 const args: ts.ObjectLiteralExpression[] = [];
 const visit = (node: ts.Node) => {
  if (ts.isCallExpression(node) && node.expression.getText(tree) === "createFrameworkOsDevConfig" && node.arguments[0] && ts.isObjectLiteralExpression(node.arguments[0])) args.push(node.arguments[0]);
  ts.forEachChild(node, visit);
 };
 visit(tree);
 expect(args).toHaveLength(1);
 expect(args[0]!.properties.some(property => ts.isSpreadAssignment(property) || ("name" in property && property.name?.getText(tree) === "engines"))).toBe(false);
});

test("every engine package, shipped or stubbed, stands where the bundle layout names a chunk", () => {
  const workspace = "/workspace", products = "/workspace/.cache/products", layout = distributionLayoutForModeV1(workspace, products, "release");
  const modules = Object.values(distributionEngineModulesV1(products, "release"));
  expect(modules.length).toBe(6);
  for (const module of modules) expect(distributionChunkName(layout, { facadeModuleId: relative(workspace, module).replaceAll("\\", "/"), moduleIds: [] })).toStartWith(layout.bundles + "/");
});


test("GIS contributions select their exact staged distribution inputs", () => {
  const db = new Database(":memory:");
  try {
    const validate = new Ajv().compile(contributionSchema.properties.engines);
    for (const raw of [map, terrain]) {
      expect(validate(raw.engines)).toBe(true);
      expect(loadDevContribution(process.cwd(), { devContribution: raw.browserEntry.replace("🚀️entry/", "🧬️schema/").replace(/\.ts$/, ".json") })?.engines).toEqual(gis.engines);
      for (const engines of [["surface", "surface"], ["unknown"], [1]]) {
        expect(validate(engines)).toBe(false);
        expect(() => parseDevContribution({ ...raw, engines })).toThrow();
      }
      const contribution = parseDevContribution(raw);
      expect(contribution.engines).toEqual(gis.engines);
      expect(() => siteEngineEnvironmentV1({ engines: null }, {}, contribution.engines)).toThrow();
      const environment = siteEngineEnvironmentV1(undefined, {}, contribution.engines);
      expect(siteEngineEnvironmentV1({ engines: ["editor"] }, {}, contribution.engines).SEMIO_SITE_ENGINES).toBe("editor");
      expect(siteEngineEnvironmentV1({ engines: ["editor"] }, { SEMIO_SITE_ENGINES: "flow" }, contribution.engines).SEMIO_SITE_ENGINES).toBe("flow");
      for (const mode of gis.profiles as ("prototype" | "release")[]) {
        const root = "/products", paths = frameworkOsViteArtifactPathsV1(root, mode);
        const requested = distributionArtifactInputsV1(root, mode, environment, []).map(row => row.path);
        const engines = frameworkOsEngineDeliveriesV1(root, { version: 1, mode, facet: "distribution" });
        for (const engine of engines) {
          const oracle = db.query("select exists(select 1 from json_each(?1) where value=?2) selected").get(JSON.stringify(gis.engines), engine.id) as {selected:number};
          expect(requested.includes(engine.request.path), engine.id).toBe(Boolean(oracle.selected));
        }
        expect(requested).toContain(paths.fonts);
        expect(paths.canvas.length).toBeGreaterThan(0);
        for (const tree of paths.canvas) expect(requested).toContain(tree.root);
        expect(requested).not.toContain(paths.flow);
      }
    }
  } finally { db.close(); }
});
