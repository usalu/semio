import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import graphlib from "graphlib";
import { parse } from "smol-toml";
import { expect, test } from "vitest";
import { resolvePlaygroundBoot } from "@semio-tech/framework";
import type { GeneratedCatalogProjection } from "@semio-tech/plugin-registry/catalog-view";
import { buildPlaygroundSession } from "@semio-tech/plugin-registry/playground/session";
import { parsePlaygroundBlock } from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🔎️discovery/🟦️.ts";
import { parseDevContribution } from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧩️contribution/🧬️schema/🟦️.ts";
import { composeSpecificOsCatalogV1 } from "../../../../🧑‍💻dev/🧩️catalog/🟦️.ts";
import { createRemodelViteConfig } from "../../../../🧑‍💻dev/🎭️variants/📸️remodel/🏗️builder/🌐️vite/🧩️common.ts";
import { preparedLocalSiteCatalogV1 } from "../../../../🧑‍💻dev/🧩️catalog/🧭️session/🟦️.ts";
import fixture from "./🔣️.json";
import localSite from "./🧫️local-site.json";
import localIdentity from "../../../../🧑‍💻dev/🎭️variants/📸️remodel/🧩️session-catalog/🧬️schema/🔣️.json";

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, "../../../../..");
const read = (path: string) => readFileSync(resolve(root, path), "utf8");
const admission = () => ({ maxBytes: 2097152, maxRows: 512, maxEdges: 4096, maxWork: 65536, deadlineMs: performance.now() + 30000, now: () => performance.now(), cancelled: () => false, progress: () => {} });
const playgrounds = () => read(fixture.manifest).split("[[package.metadata.semio.playground]]").slice(1).map(block => parsePlaygroundBlock(block.split("\n[")[0]!, "remodel", dirname(fixture.manifest))).filter(row => row !== undefined);
const projection = () => ({ entries: fixture.entries, playgrounds: playgrounds() }) as unknown as GeneratedCatalogProjection;

test("the remodel editor launches with its authored browser contribution", () => {
  const source = read(fixture.manifest);
  const manifest = parse(source);
  const rows = (manifest.package as { metadata: { semio: { playground: { variant: string; devContribution?: string }[] } } }).metadata.semio.playground;
  const row = rows.find(candidate => candidate.variant === fixture.variant);
  expect(row).toMatchObject({ app: fixture.app, ports: fixture.ports, devContribution: fixture.ownerRoot + "/🧬️schema/🔣️.json" });
  const discovered = playgrounds().find(candidate => candidate.variant === fixture.variant);
  expect(discovered?.devContribution).toBe(row!.devContribution);
  const contribution = parseDevContribution(JSON.parse(read(discovered!.devContribution!)));
  expect(contribution.ownerRoot).toBe(fixture.ownerRoot);
  expect(read(contribution.browserEntry)).toContain("bootFrameworkOsDev");
  expect(read(contribution.viteConfig)).toContain("createRemodelViteConfig");
  const captured: Parameters<Parameters<typeof createRemodelViteConfig>[0]>[0][] = [];
  createRemodelViteConfig(((input: typeof captured[number]) => { captured.push(input); return () => Promise.resolve({}); }) as never);
  const options = captured[0]!;
  expect(Array.isArray(options.inventory.playgrounds)).toBe(true);
  expect(options.browserEntry).toBe("/@fs/" + resolve(root, contribution.browserEntry).replaceAll("\\", "/"));
  expect(options.browserSessionFactories).toEqual(contribution.browserSessionFactories);
  expect(typeof options.localInventory).toBe("function");
  expect(options.localCatalogModule).toBe(resolve(root, fixture.ownerRoot, "🧩️session-catalog/🌐️local.ts"));
});

test("the local Remodel catalog admits exactly its staged session", () => {
  const session = buildPlaygroundSession(localSite.variant, localSite as unknown as GeneratedCatalogProjection);
  expect(localIdentity).toEqual({ variant: localSite.variant, pluginId: "remodel", app: localSite.app });
  const run = (entries: unknown, value: unknown) => preparedLocalSiteCatalogV1(entries, localSite.playgrounds, value, localIdentity, "https://example.test/", admission());
  const result = run(localSite.entries, session);
  const graph = new graphlib.Graph();
  for (const entry of localSite.entries) {
    graph.setNode(entry.pluginId);
    for (const dependency of entry.dependsOn) graph.setEdge(entry.pluginId, dependency);
  }
  expect(result.targets.map(row => row.pluginId).sort()).toEqual(graphlib.alg.preorder(graph, ["remodel"]).sort());
  expect(result.playgrounds[0]!.app).toBe(localSite.app);
  expect(() => run(localSite.entries, { ...session, variant: "other" })).toThrow();
  expect(() => run([...localSite.entries, { ...localSite.entries[0]!, pluginId: "other", directoryName: "📦️other" }], session)).toThrow();
});

test("the selected editor session names the remodel contribution", () => {
  const catalog = projection();
  const session = buildPlaygroundSession(fixture.variant, catalog);
  expect(catalog.playgrounds.find(row => row.variant === fixture.variant)?.devContribution).toBe(fixture.ownerRoot + "/🧬️schema/🔣️.json");
  expect(session.defaultAppId).toBe(fixture.app);
  expect(session.plugins.map(plugin => plugin.pluginId)).toContain("remodel");
});

test("the browser boot planner selects the same remodel editor from a supplied catalog", () => {
  const { catalog } = composeSpecificOsCatalogV1("http://localhost:6063/", admission(), undefined, projection());
  const boot = resolvePlaygroundBoot(catalog, fixture.variant);
  expect(boot.dependencyErrors).toEqual([]);
  expect(boot.defaultAppId).toBe(fixture.app);
  expect(boot.plugins.map(plugin => plugin.pluginId).sort()).toContain("remodel");
});

test("the hosted two-person session boots the space shell with the remodel guest only", () => {
  const manifest = parse(read(fixture.manifest));
  const rows = (manifest.package as { metadata: { semio: { playground: { variant: string; hosted_by?: string; ports: { react: number; wgpu: number } }[] } } }).metadata.semio.playground;
  expect(rows.find(candidate => candidate.variant === fixture.hosted.variant)).toMatchObject({ hosted_by: "space", ports: fixture.hosted.ports });
  const row = playgrounds().find(candidate => candidate.variant === fixture.hosted.variant);
  expect(row).toMatchObject({ variant: fixture.hosted.variant, pluginId: "space", guests: ["remodel"], ports: fixture.hosted.ports });
  const contribution = parseDevContribution(JSON.parse(read(row!.devContribution!)));
  expect(contribution.ownerRoot).toBe(fixture.hosted.ownerRoot);
  expect(contribution.localHub).toBeUndefined();
  const session = buildPlaygroundSession(fixture.hosted.variant, projection());
  expect(session.hostMode).toBe(true);
  expect(session.plugins.map(plugin => plugin.pluginId).sort()).toEqual(fixture.hosted.plugins);
  const graph = new graphlib.Graph();
  for (const entry of fixture.entries) graph.setNode(entry.pluginId);
  for (const entry of fixture.entries) for (const dependency of entry.dependsOn) graph.setEdge(entry.pluginId, dependency);
  expect(graphlib.alg.preorder(graph, [row!.pluginId, ...row!.guests!]).sort()).toEqual(fixture.hosted.plugins);
  const { catalog } = composeSpecificOsCatalogV1("http://localhost:6065/", admission(), undefined, projection());
  const boot = resolvePlaygroundBoot(catalog, fixture.hosted.variant);
  expect(boot.dependencyErrors).toEqual([]);
  expect(boot.plugins.map(plugin => plugin.pluginId).sort()).toEqual(fixture.hosted.plugins);
});
