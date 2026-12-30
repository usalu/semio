import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { Logger, NodeIO } from "@gltf-transform/core";
import Ajv from "ajv";
import meshRoutes from "./🔣️mesh-routes.json" with { type: "json" };
import routes from "./🔣️routes.json" with { type: "json" };
import site from "../🌐️site/🔣️.json" with { type: "json" };

const root = new URL("../../../../../", import.meta.url);
const cratePath = "🌎️hub/🧩️compositions/🧱️block/🧩️component/📦️packages/🦀️rust";
const manifest = new URL(`${cratePath}/Cargo.toml`, root);
const contributionPath = "✏️s/🧑‍💻dev/🎭️variants/🧱️block/🧬️schema/🔣️.json";

test("the Block site's builder hands the site to the shell's configuration, so its documents live in the browser library", async () => {
  const declared = await Bun.file(new URL("../🌐️site/🔣️.json", import.meta.url)).json() as { readonly staticLocalStorage?: boolean };
  expect(declared.staticLocalStorage).toBe(true);
  const builder = await Bun.file(new URL("../🏗️builder/🌐️vite/🟦️.ts", import.meta.url)).text();
  expect(builder).toMatch(/createFrameworkOsDevConfig\(\{[^}]*\n  site,\n/u);
});

test("each Block editor is declared with a specific browser contribution", () => {
  const { package: { metadata: { semio: { playground } } } } = Bun.TOML.parse(readFileSync(manifest, "utf8")) as {
    package: { metadata: { semio: { playground: { variant: string; app: string; devContribution?: string }[] } } };
  };
  expect(playground.map(({ variant, app }) => ({ variant, app }))).toEqual(routes);
  expect(playground.map(({ devContribution }) => devContribution)).toEqual(routes.map(() => contributionPath));
});

test("spatial Block editors publish their example meshes", async () => {
  const { package: { metadata: { semio: { assets } } } } = Bun.TOML.parse(readFileSync(manifest, "utf8")) as {
    package: { metadata: { semio: { assets: { kind: string; route: string; app?: string; catalog: string }[] } } };
  };
  const mesh = assets.filter(({ kind, route }) => kind === "mesh-collection" && route === "/mesh");
  expect(mesh).toHaveLength(1);
  for (const app of meshRoutes.apps) expect(mesh.some(row => row.app === undefined || row.app === app)).toBe(true);
  for (const { catalog } of mesh) {
    const data = JSON.parse(readFileSync(new URL(catalog, root), "utf8")) as {
      entries: { url: string; source: string }[];
      collections: { catalog: string; root: string }[];
    };
    const sources = new Map(data.entries.map(({ url, source }) => [url, source]));
    for (const child of data.collections) {
      const { entries } = JSON.parse(readFileSync(new URL(child.catalog, root), "utf8")) as {
        entries: { url: string; path: string }[];
      };
      for (const entry of entries) sources.set(entry.url, `${child.root}/${entry.path}`);
    }
    const reader = new NodeIO().setLogger(new Logger(Logger.Verbosity.ERROR));
    for (const model of meshRoutes.models) {
      const source = sources.get(model.url);
      expect(source).toBeDefined();
      const parsed = await reader.readBinary(readFileSync(new URL(source!, root)));
      const primitives = parsed.getRoot().listMeshes().flatMap(mesh => mesh.listPrimitives());
      expect(primitives).toHaveLength(model.primitives);
      expect(primitives.every(primitive => (primitive.getAttribute("POSITION")?.getCount() ?? 0) > 0)).toBe(true);
    }
  }
});

test("the runtime catalog projects the site contribution and mesh route for every Block editor", async () => {
  const { parseAssetsForCrate, parsePlaygroundsForCrate } = await import(new URL(
    "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🔎️discovery/🟦️.ts", root,
  ).href);
  const workspace = fileURLToPath(root);
  const path = fileURLToPath(manifest);
  const assets = parseAssetsForCrate(path, workspace);
  const playgrounds = parsePlaygroundsForCrate(path, "block", cratePath, workspace);
  expect(playgrounds.map(({ variant, app }) => ({ variant, app }))).toEqual(routes);
  for (const { app, devContribution } of playgrounds) {
    expect(devContribution).toBe(contributionPath);
    expect(assets.filter(asset => asset.app === undefined || asset.app === app).map(asset => asset.route)).toContain("/mesh");
  }
});

test("the Semio site declares all Block editors and their artwork", () => {
  const schema = new URL("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🧬️schema/🔣️.json", root);
  const validate = new Ajv({ strict: false }).compile(JSON.parse(readFileSync(schema, "utf8")));
  expect(validate(site)).toBe(true);
  expect(site.editors.map(({ variant }) => variant)).toEqual(routes.map(({ variant }) => variant));
  for (const image of [site.icon, ...site.editors.map(({ picture }) => picture)]) {
    expect(readFileSync(new URL(`../🌐️site/${image}`, import.meta.url), "utf8")).toMatch(/^<svg\b/u);
  }
});

test("the Semio publisher links each editor and embeds its selected variant", async () => {
  const { renderStartPageV1, renderEditorPageV1 } = await import(new URL(
    "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📄️pages/🟦️.ts", root,
  ).href);
  const start = renderStartPageV1(site);
  const shell = '<!doctype html><html><head><title>Semio</title></head><body><div id="root"></div></body></html>';
  for (const { variant } of routes) {
    expect(start).toContain(`href="/${variant}/"`);
    expect(renderEditorPageV1(shell, site, variant)).toContain(`"current":"${variant}"`);
  }
});
