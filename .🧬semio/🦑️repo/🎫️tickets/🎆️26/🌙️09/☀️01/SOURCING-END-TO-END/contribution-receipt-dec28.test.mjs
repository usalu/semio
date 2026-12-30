import assert from "node:assert/strict";
import test from "node:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import ts from "typescript";
import cases from "./contribution-receipt-cases-dec28.json" with { type: "json" };

const root = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements";
const { createContributionsPublisher } = await import(pathToFileURL(resolve(root + "/🛠️ShellHelpers/🧩️contributions/🟦️.ts")));
const { appContributionCommandV1, contributionCommandArgumentsV1 } = await import(pathToFileURL(resolve(root + "/🛠️ShellHelpers/🧩️contributions/📨️command/🟦️.ts")));
const { contributionDefinitionModulesV1, streamContributionDefinitionsV1 } = await import(pathToFileURL(resolve("🧰️framework/🔨️modules/🧩️contribution-store/🚚️delivery/🟦️.ts")));
const file = root + "/🏛️ShellHost/🔁️contributions-refresh/🟦️.ts";
const tree = ts.createSourceFile(file, readFileSync(file, "utf8"), ts.ScriptTarget.Latest, true);
let install;
function visit(node) {
  if (ts.isPropertyAssignment(node) && node.name.getText(tree) === "install" && ts.isArrowFunction(node.initializer) && node.initializer.parameters.length === 4) install = node.initializer.getText(tree);
  ts.forEachChild(node, visit);
}
visit(tree);
assert.ok(install);
const js = ts.transpile(`const install = ${install};`, { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.None });
const createInstall = new Function("appContributionCommandV1", "contributionCommandArgumentsV1", "pluginInstanceWasRetiredV1", "isPluginInstanceRetiredV1", "encodeAppCommandInvocation", "contributionDefinitionModulesV1", "streamContributionDefinitionsV1", js + "\nreturn install;");
const actualInstall = createInstall(appContributionCommandV1, contributionCommandArgumentsV1, () => false, () => false, (_plugin, _app, id, args) => ({ id, args }), contributionDefinitionModulesV1, streamContributionDefinitionsV1);

for (const row of cases) test(row.name, async () => {
  const key = { pluginId: "sourcing", appId: "editor", instanceId: 7, consumedTopics: ["sourcing.module"] };
  const app = { id: key.appId, commands: [{ id: "setContributions" }] };
  const calls = [], receipts = [];
  const handle = { pluginId: key.pluginId, ...(row.kind === "ready" ? { handleCommand: async (id, command) => { calls.push([id, command]); return {}; } } : {}) };
  const environment = { session: { ...key, app }, loadedPlugins: row.kind === "missing-receiver" ? [] : [{ handle }], targetViewState: {}, dispatchDeferredEffects() {} };
  const publisher = createContributionsPublisher({ registryGeneration: () => "one", buildPack: () => "[{}]", install: actualInstall, onInstalled: (_, json) => receipts.push(json) });
  assert.equal((await publisher.publish(key, environment)).status, row.expected);
  assert.deepEqual(receipts, row.kind === "ready" ? ["[{}]"] : []);
  assert.equal(publisher.installedFor(key), row.kind === "ready" ? "[{}]" : null);
  assert.equal(calls.length, row.kind === "ready" ? 1 : 0);
  if (row.kind === "ready") assert.equal(calls[0][0], key.instanceId);
  else {
    environment.loadedPlugins = [{ handle: { pluginId: key.pluginId, handleCommand: async (id, command) => { calls.push([id, command]); return {}; } } }];
    assert.equal((await publisher.publish(key, environment)).status, "installed");
    assert.deepEqual(receipts, ["[{}]"]);
    assert.equal(calls[0][0], key.instanceId);
  }
});

test("streamed receiver gets only its declared payload owner", async () => {
  const key = { pluginId: "sourcing", appId: "editor", instanceId: 7, consumedTopics: ["sourcing.module"] };
  const app = { id: key.appId, commands: ["beginContribution", "contributionPage", "activateContributions"].map(id => ({ id })) };
  const calls = [], receipts = [];
  const handle = { pluginId: key.pluginId, handleCommand: async (id, command) => { calls.push([id, command]); return {}; } };
  const environment = { session: { ...key, app }, loadedPlugins: [{ handle }], targetViewState: {}, definitionScope: { topic: "sourcing.module", payloadAppId: "sourcing-curation", authoredModuleIds: new Set(["beams"]) }, dispatchDeferredEffects() {} };
  const entry = (appId, moduleId, definitionJson) => ({ topicContribution: { topic: "sourcing.module", payload: { appId, moduleId, definitionJson } } });
  const pack = JSON.stringify([entry("sourcing-curation", "beams"), entry("other", "bad id"), entry("sourcing-curation", "correct", "{}")]);
  const publisher = createContributionsPublisher({ registryGeneration: () => "one", buildPack: () => pack, install: actualInstall, onInstalled: (_, json) => receipts.push(json) });
  assert.equal((await publisher.publish(key, environment)).status, "installed");
  assert.deepEqual(calls.map(([id, command]) => [id, command.id]), [[7, "beginContribution"], [7, "contributionPage"], [7, "activateContributions"]]);
  assert.deepEqual(calls.at(-1)[1].args.roster.map(row => row.moduleId), ["correct"]);
  assert.deepEqual(receipts, [pack]);
});
