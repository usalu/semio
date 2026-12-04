import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { generation3dDeployment, verifyGeneration3dSourceCoverage } from "./generation3d-source-proof.mjs";

const workspace = process.cwd();
const read = name => JSON.parse(readFileSync(resolve(workspace, "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated", name), "utf8"));
const projection = { entries: read("🔌️plugins.json"), playgrounds: read("🎠️playgrounds.json") };
const law = JSON.parse(readFileSync(new URL("./🧫️full-browser-closure.json", import.meta.url), "utf8"));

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
