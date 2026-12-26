import { describe, expect, test } from "bun:test";
import Ajv from "ajv";
import graphlib from "graphlib";
import { parse } from "smol-toml";
import { resolvePlaygroundBoot, resolvePluginHostConfig } from "@semio-tech/framework-kernel";
import { hostedPlaygroundOwnerV1, playgroundClosureRootsV1, runtimeComponentClosure } from "../../../../../../🦑️repo/🔨️modules/📚️library/🕸️dependencies/🧩️runtime/🟨️.mjs";
import { admitPluginCatalogV1, isHostPlaygroundFilter, pluginCatalogV1 } from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";
import { filterProjectedPluginRegistry, parseProjectedPlaygroundV1 } from "../../📖️catalog-view/🟦️.ts";
import { parsePlaygroundBlock } from "../../🎮️playground/🔎️discovery/🟦️.ts";
import fixture from "../🧫️fixtures/🤝️hosted-playground/🔣️.json";

const row = parsePlaygroundBlock(fixture.toml, fixture.declaringPluginId, "compositions/sketch")!;
const components: readonly Readonly<{ pluginId: string; dependsOn: readonly string[]; consumes: readonly string[]; contributes: readonly string[]; host?: unknown }>[] = fixture.components;
const entries = components.map(component => ({ ...component, role: "plugin" as const }));

/** 🔮️ Third-party reachability over the same dependency and topic edges. */
function reachable(roots: readonly string[]): string[] {
  const graph = new graphlib.Graph();
  for (const component of components) graph.setNode(component.pluginId);
  for (const component of components) {
    for (const dependency of component.dependsOn) graph.setEdge(component.pluginId, dependency);
    for (const contributor of components) if (contributor.contributes.some(topic => component.consumes.includes(topic))) graph.setEdge(component.pluginId, contributor.pluginId);
  }
  return graphlib.alg.preorder(graph, [...roots]).sort();
}

describe("a hosted playground row", () => {
  test("boots the named host with the declaring component as its guest", () => {
    const authored = parse(fixture.toml) as Record<string, unknown>;
    expect(hostedPlaygroundOwnerV1(authored, fixture.declaringPluginId)).toEqual({ pluginId: fixture.expected.pluginId, guests: fixture.expected.guests });
    expect({ pluginId: row.pluginId, guests: row.guests }).toEqual({ pluginId: fixture.expected.pluginId, guests: fixture.expected.guests });
    expect(parseProjectedPlaygroundV1(JSON.parse(JSON.stringify({ ...row, examples: [], engines: [], assets: [] }))).guests).toEqual(fixture.expected.guests);
  });

  test("refuses conflicting or malformed host and guest declarations", () => {
    for (const refused of fixture.refused) expect(() => hostedPlaygroundOwnerV1(refused, fixture.declaringPluginId)).toThrow();
  });

  test("closes over host and guest only, at boot and full scope", () => {
    for (const scope of ["boot", "full"] as const) expect(runtimeComponentClosure(components, playgroundClosureRootsV1(row, scope))).toEqual(fixture.expected.plugins);
    expect(reachable([fixture.expected.pluginId, ...fixture.expected.guests])).toEqual(fixture.expected.plugins);
    expect(runtimeComponentClosure(components, playgroundClosureRootsV1({ pluginId: fixture.expected.pluginId }))).toEqual(fixture.expected.hostAlone);
  });

  test("filters the projected catalog to the same components", () => {
    const projection = { entries, playgrounds: [row] } as never;
    expect(filterProjectedPluginRegistry(projection, row.variant).map(entry => entry.pluginId)).toEqual(fixture.expected.plugins);
    expect(isHostPlaygroundFilter(row.variant, [row], entries)).toBe(false);
  });

  test("is admitted and boots the host shell without the rest of the catalog", () => {
    const input = {
      version: 1,
      targets: components.map(component => ({ pluginId: component.pluginId, wasmOut: component.pluginId + ".wasm", moduleUrl: `https://example.test/${component.pluginId}.js`, role: "plugin", dependsOn: component.dependsOn, contributes: component.contributes, consumes: component.consumes, activationEvents: [], capabilities: [] })),
      hosts: [{ pluginId: fixture.expected.pluginId, landingAppId: "home", hostAppId: "studio" }],
      playgrounds: [{ variant: row.variant, pluginId: row.pluginId, guests: row.guests, aliases: row.aliases }],
    };
    expect(new Ajv({ strict: false }).compile(schema)(input)).toBe(true);
    const catalog = pluginCatalogV1(admitPluginCatalogV1(input, { maxBytes: 65536, maxRows: 32, maxEdges: 64, maxWork: 1024, deadlineMs: 30000, now: () => 0, cancelled: () => false, progress: () => {} }));
    const boot = resolvePlaygroundBoot(catalog, row.variant);
    expect(boot.dependencyErrors).toEqual([]);
    expect(boot.plugins.map(plugin => plugin.pluginId).sort()).toEqual(fixture.expected.plugins);
    expect(resolvePluginHostConfig(catalog, row.variant)?.hostAppId).toBe("studio");
    expect(() => admitPluginCatalogV1({ ...input, playgrounds: [{ ...input.playgrounds[0], guests: ["absent"] }] }, { maxBytes: 65536, maxRows: 32, maxEdges: 64, maxWork: 1024, deadlineMs: 30000, now: () => 0, cancelled: () => false, progress: () => {} })).toThrow();
  });
});

test("a standalone app includes its extra guests without changing its launch app", () => {
  const { toml, app, guests, plugins } = fixture.standalone;
  const authored = parse(toml) as Record<string, unknown>;
  const direct = hostedPlaygroundOwnerV1(authored, fixture.declaringPluginId);
  expect(direct).toEqual({ pluginId: fixture.declaringPluginId, guests });
  const playground = parsePlaygroundBlock(toml, fixture.declaringPluginId, "compositions/sketch")!;
  expect(playground.app).toBe(app);
  expect(playground.guests).toEqual(guests);
  for (const scope of ["boot", "full"] as const) expect(runtimeComponentClosure(components, playgroundClosureRootsV1(playground, scope))).toEqual(plugins);
  expect(reachable([fixture.declaringPluginId, ...guests])).toEqual(plugins);
  expect(filterProjectedPluginRegistry({ entries, playgrounds: [playground] } as never, playground.variant).map(entry => entry.pluginId)).toEqual(plugins);
  const input = {
    version: 1,
    targets: components.map(component => ({ pluginId: component.pluginId, wasmOut: component.pluginId + ".wasm", moduleUrl: `https://example.test/${component.pluginId}.js`, role: "plugin", dependsOn: component.dependsOn, contributes: component.contributes, consumes: component.consumes, activationEvents: [], capabilities: [] })),
    hosts: [],
    playgrounds: [{ variant: playground.variant, pluginId: playground.pluginId, guests, aliases: playground.aliases, app }],
  };
  expect(new Ajv({ strict: false }).compile(schema)(input)).toBe(true);
  const catalog = pluginCatalogV1(admitPluginCatalogV1(input, { maxBytes: 65536, maxRows: 32, maxEdges: 64, maxWork: 1024, deadlineMs: 30000, now: () => 0, cancelled: () => false, progress: () => {} }));
  const boot = resolvePlaygroundBoot(catalog, playground.variant);
  expect(boot.defaultAppId).toBe(app);
  expect(boot.plugins.map(plugin => plugin.pluginId).sort()).toEqual(plugins);
  expect(resolvePluginHostConfig(catalog, playground.variant)).toBeUndefined();
});
