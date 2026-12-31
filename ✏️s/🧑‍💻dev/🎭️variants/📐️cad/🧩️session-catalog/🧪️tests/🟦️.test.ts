import { readFile, stat } from "node:fs/promises";
import { join, resolve } from "node:path";
import { createAssetBuildPluginsV1 } from "@semio-tech/assets/resolver/dispatch";
import { expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "./🔣️.json";
import schema from "./🔣️schema.json";
import { localCadBuildInventoryV1 } from "../../🏗️builder/🌐️vite/🟦️.ts";
import { preparedCadCatalogV1 } from "../🟦️.ts";
import { parseAssetsForCrate } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🔎️discovery/🟦️.ts";
import { buildPlaygroundSession } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🧭️session/🟦️.ts";

const control = () => ({ maxBytes: 2097152, maxRows: 512, maxEdges: 4096, maxWork: 65536, deadlineMs: Date.now() + 30000, now: Date.now, cancelled: () => false, progress: () => {} });

test("the held CAD session exposes its primary and four extension browser routes", () => {
  expect(new Ajv({ strict: true }).validate(schema, fixture)).toBe(true);
  for (const row of fixture.cases) {
    const projection = structuredClone({ entries: fixture.entries, playgrounds: fixture.playgrounds });
    let session = buildPlaygroundSession(fixture.variant, projection as never);
    let variant = fixture.variant;
    switch (row.mutation) {
      case "variant": session = { ...session, variant: "s" }; break;
      case "app": session = { ...session, defaultAppId: "wrong" }; break;
      case "host": session = { ...session, hostMode: true }; break;
      case "route": session = { ...session, plugins: session.plugins.map((plugin, index) => index === 1 ? { ...plugin, moduleUrl: "https://foreign.test/bridge.js" } : plugin) }; break;
      case "absent": session = { ...session, plugins: session.plugins.slice(0, -1) }; break;
      case "dependency": session = { ...session, plugins: session.plugins.map((plugin, index) => index === 1 ? { ...plugin, dependencies: [...plugin.dependencies, { pluginId: "foreign" }] } : plugin) }; break;
      case "dispatch": variant = "s"; break;
    }
    const admit = () => preparedCadCatalogV1(projection.entries, projection.playgrounds, session, variant, fixture.base, control());
    if (!row.accepted) {
      expect(admit, row.id).toThrow();
      continue;
    }
    const projected = admit();
    const origin = fixture.base.split("/").slice(0, 3).join("/");
    const expected = Object.fromEntries(projection.entries.map(entry => {
      const prefix = entry.role === "extension" ? "🧩️extension-modules" : "🔌️plugin-modules";
      const route = [prefix, entry.directoryName, "🌉️bridge.js"].map(encodeURIComponent).join("/");
      return [entry.pluginId, `${origin}/${route}`];
    }));
    expect(Object.fromEntries(projected.targets.map(row => [row.pluginId, row.moduleUrl]))).toEqual(expected);
    expect(projected.playgrounds).toEqual(fixture.playgrounds);
    expect(projected.hosts).toEqual([]);
  }
});

test("the held CAD playground has a static asset owner for its starter and model definitions", async () => {
  const workspace = resolve(import.meta.dirname, "../../../../../..");
  const owner = join(workspace, fixture.assets.manifest);
  const crate = Bun.TOML.parse(await readFile(owner, "utf8")) as {
    package: { metadata: { semio: { assets: { kind: string; route: string; root: string; app: string }[] } } };
  };
  const assets = parseAssetsForCrate(owner, workspace).filter(asset => asset.app === fixture.app);
  const authored = crate.package.metadata.semio.assets.find(row => row.route === fixture.assets.route)!;
  expect(assets).toContainEqual(authored);

  const playground = { ...fixture.playgrounds[0], assets: [...assets, { ...authored, app: "foreign", route: "/foreign" }] };
  const inventory = localCadBuildInventoryV1({ entries: fixture.entries, playgrounds: [playground] } as never);
  const plugins = createAssetBuildPluginsV1(workspace, inventory.playgrounds[0]!.assets, inventory.assetProviders);
  expect(plugins.some(plugin => plugin.name.endsWith("/foreign"))).toBe(false);
  expect(plugins.some(plugin => plugin.name === `static-dir-build${fixture.assets.route}`)).toBe(true);
  for (const file of fixture.assets.required) {
    expect((await stat(join(workspace, authored.root, file))).isFile()).toBe(true);
  }
});
