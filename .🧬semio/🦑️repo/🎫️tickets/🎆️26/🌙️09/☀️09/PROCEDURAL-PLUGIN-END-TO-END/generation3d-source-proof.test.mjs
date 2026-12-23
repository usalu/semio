import { test } from "node:test";
import assert from "node:assert/strict";
import { existsSync,readFileSync } from "node:fs";
import { resolve } from "node:path";
import { generation3dCatalogEvidence, generation3dDeployment, verifyGeneration3dSourceCoverage } from "./generation3d-source-proof.mjs";

const workspace = process.cwd();
const read = name => JSON.parse(readFileSync(resolve(workspace, "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated", name), "utf8"));
const projection = { entries: read("🔌️plugins.json"), playgrounds: read("🎠️playgrounds.json") };
const law = JSON.parse(readFileSync(new URL("./🧫️full-browser-closure.json", import.meta.url), "utf8"));

test("explicit live catalog works without environment and held identity cannot be substituted", async () => {
 const previous=process.env.SEMIO_PLUGIN_CATALOG;delete process.env.SEMIO_PLUGIN_CATALOG;
 try {
  const live=await generation3dCatalogEvidence(workspace);assert.equal(generation3dDeployment(live.projection).length,13);assert.equal(Object.keys(live.hashes).length,2);
  const cut="c8ab41b2bf99a9b196c49ff49dab318b5bf2e823bb53e842c82cd3534104839a";
  if(existsSync(resolve(workspace,".cache/s/c8ab41b2bf99/.snapshot.json"))){const held=await generation3dCatalogEvidence(workspace,cut);assert.equal(held.cut,cut);assert.equal(generation3dDeployment(held.projection).length,13);await assert.rejects(()=>generation3dCatalogEvidence(workspace,cut.slice(0,-1)+"0"));}
  await assert.rejects(()=>generation3dCatalogEvidence(resolve(workspace,".."),cut));
 } finally {if(previous===undefined)delete process.env.SEMIO_PLUGIN_CATALOG;else process.env.SEMIO_PLUGIN_CATALOG=previous;}
});

test("the browser proof follows every component in the authored runtime closure", () => {
  const selected = generation3dDeployment(projection);
  assert.deepEqual(selected.map(row => [row.pluginId, row.role]), law.roles);
  assert.equal(new Set(selected.map(row => row.directoryName)).size, selected.length);
});

test("receipt coverage checks every authored provider before reading staged witnesses", () => {
  const rows = law.roles.map(([pluginId]) => ({ pluginId }));
  const proof = ids => verifyGeneration3dSourceCoverage(workspace, workspace, ids, projection);
  assert.throws(() => proof(rows.filter(row => row.pluginId !== "playbook-module-procedural")), /Missing activated components: playbook-module-procedural/u);
  assert.throws(() => proof(rows), /flow: current component source proof required \(receipt-missing\)/u);
});
