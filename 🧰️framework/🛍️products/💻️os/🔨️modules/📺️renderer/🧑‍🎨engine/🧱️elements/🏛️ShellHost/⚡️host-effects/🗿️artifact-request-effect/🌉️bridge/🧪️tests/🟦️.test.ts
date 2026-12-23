import { expect, test } from "bun:test";
import { descriptorCreatableArtifactKinds } from "../../../../../../../../🔌️plugin/📇️registry/🔎️discovery/🟦️.ts";
import { createShellArtifactBridgeV1 } from "../🟦️.ts";
import fixtures from "./🧫️fixtures/🔣️.json" with { type: "json" };

test("the bridge lists no program before a session exists", () => {
  const bridge = createShellArtifactBridgeV1({ sessionRef: { current: null }, openDocumentSessionsRef: { current: new Map() }, localCatalogRef: { current: { documents: [] } } } as unknown as Parameters<typeof createShellArtifactBridgeV1>[0]);
  expect([bridge.instances(), bridge.closed()]).toEqual([[], []]);
});

test("only a kind with an editor that persists it is announced as creatable", () => {
  expect(descriptorCreatableArtifactKinds(fixtures.descriptor)).toEqual(fixtures.creatable);
});

for (const scenario of fixtures.cases) test(scenario.name, async () => {
  const installed: string[] = [];
  const program = (pluginId: string) => ({ handle: { pluginId, createApp: async () => 7 }, manifest: { apps: pluginId === "s.note" ? fixtures.descriptor.manifest.apps : [] } });
  const loadedPluginsRef = { current: scenario.loaded.map(program) };
  const bridge = createShellArtifactBridgeV1({
    loadedPluginsRef, sessionRef: { current: null }, openDocumentSessionsRef: { current: new Map() }, localDataDir: "data",
    catalog: { plugins: fixtures.catalog, extensions: [] }, pluginOpInFlightRef: { current: { waitForRelease: async () => {} } }, refreshUiRef: { current: null },
    installPlugin: async (pluginId: string) => {
      installed.push(pluginId);
      if (scenario.failing) return "failed";
      loadedPluginsRef.current = [...loadedPluginsRef.current, program(pluginId)];
      return "loaded";
    },
  } as unknown as Parameters<typeof createShellArtifactBridgeV1>[0]);
  expect(bridge.creatable()).toEqual(scenario.offered);
  const spawned = await bridge.spawn(scenario.spawn, "Plan");
  expect(installed).toEqual(scenario.installed);
  if (scenario.refused !== undefined) expect(spawned).toBe(scenario.refused);
  else expect(spawned).toMatchObject({ pluginId: "s.note", instanceId: 7, kind: scenario.spawn, name: "Plan" });
});

const afterReload = (installed: string[], failing = false) => {
  const loadedPluginsRef = { current: [] as unknown[] };
  return createShellArtifactBridgeV1({
    loadedPluginsRef, sessionRef: { current: null }, openDocumentSessionsRef: { current: new Map() }, localCatalogRef: { current: { documents: fixtures.documents } },
    catalog: { plugins: fixtures.catalog, extensions: [] }, pluginOpInFlightRef: { current: { waitForRelease: async () => {} } }, refreshUiRef: { current: null },
    readLocalDocumentRef: { current: async () => null },
    installPlugin: async (pluginId: string) => {
      installed.push(pluginId);
      if (failing) return "failed";
      const apps = [{ id: "s.note.note@1/*#editor", role: "editor", dialect: { artifactKind: "s.note.note" }, io: { artifactSchema: "semio.note.v1" } }];
      loadedPluginsRef.current = [{ handle: { pluginId }, manifest: { apps } }];
      return "loaded";
    },
  } as unknown as Parameters<typeof createShellArtifactBridgeV1>[0]);
};

test("closed documents of unloaded plugins are listed without loading them", () => {
  const installed: string[] = [];
  expect(afterReload(installed).closed()).toEqual(fixtures.closed);
  expect(installed).toEqual([]);
});

for (const scenario of fixtures.openings) test(scenario.name, async () => {
  const installed: string[] = [];
  expect(await afterReload(installed, scenario.failing).open(scenario.documentId)).toBe(scenario.answer);
  expect(installed).toEqual(scenario.installed);
});
