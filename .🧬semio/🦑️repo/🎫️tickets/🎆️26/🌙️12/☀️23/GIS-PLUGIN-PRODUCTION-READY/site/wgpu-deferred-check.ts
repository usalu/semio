import { strict as assert } from "node:assert";
import { prepareWgpuPluginModules, createWgpuOnDemandActivator, assertWgpuPluginPlan } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧩️plugin-modules/🟦️.ts";
import { PlaygroundBootPlanner } from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🎠️kernel/🎮️playground-boot/🟦️.ts";
import fixture from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🧫️fixtures/🧩️plugin-modules/🔣️.json";
import graphlib from "graphlib";
const modules = ["gis", "stdio"].map(pluginId => ({ pluginId, moduleUrl: `https://example.test/${pluginId}.js` }));
const catalog = { plugins: modules.map(({pluginId, moduleUrl}) => ({pluginId, wasmOut: moduleUrl, role: "plugin", contributes: [], consumes: [], dependsOn: pluginId === "gis" ? ["stdio"] : [], ...(pluginId === "stdio" ? {activationEvents: ["on-artifact:markdown"]} : {})})), extensions: [], hosts: [], playgrounds: [], moduleUrl: id => modules.find(x => x.pluginId === id).moduleUrl, extensionModuleUrl: id => modules.find(x => x.pluginId === id).moduleUrl };
for (const scenario of fixture.deferredBoot) {
  const descriptor = async id => ({packageId: id, componentSha256: "a".repeat(64), manifest: {pluginId: id, label: id, version: "1.0.0", apps: [], workflows: [], examples: [], dependencies: id === "gis" ? [{pluginId: "stdio", version: "=1.0.0", ...(scenario.activation === "on-demand" ? {activation: "on-demand"} : {})}] : []}});
  const prepared = await prepareWgpuPluginModules(catalog, modules, {read: async () => { throw Error("unexpected receipt"); }}, {...(scenario.selection === "all" ? {} : {bootVariant: "gis"}), readDescriptor: descriptor});
  assert.deepEqual([...prepared.packages.keys()], ["gis", "stdio"]);
  const plan = new PlaygroundBootPlanner(prepared.catalog, "gis", undefined, scenario.selection === "all" ? "all" : "variant").finish();
  assertWgpuPluginPlan(plan, prepared, scenario.selection === "all" ? "all" : "variant");
  assert.deepEqual(plan.plugins.map(x => x.pluginId), scenario.boot);
  const graph = new graphlib.Graph({directed: true});
  for (const id of scenario.boot) graph.setNode(id);
  if (scenario.activation === "required") graph.setEdge("stdio", "gis");
  assert.deepEqual(graphlib.alg.topsort(graph), scenario.boot);
  const mounts = [];
  const activator = createWgpuOnDemandActivator(prepared, {read: async () => { throw Error("unexpected receipt"); }}, {mounted: plan.plugins, readDescriptor: descriptor, mount: async id => {mounts.push(id);}});
  const first = await activator.request({kind: "event", event: "on-artifact:markdown"});
  await activator.request({kind: "event", event: "on-artifact:markdown"});
  assert.deepEqual(first.active, scenario.demand);
  assert.deepEqual(mounts, scenario.demand);
}
console.log("WGPU deferred boot scenarios passed");
