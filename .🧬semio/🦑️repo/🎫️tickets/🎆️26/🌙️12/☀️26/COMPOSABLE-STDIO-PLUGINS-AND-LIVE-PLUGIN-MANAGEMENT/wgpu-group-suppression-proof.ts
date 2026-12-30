import { strict as assert } from "node:assert";
import { Database } from "bun:sqlite";
import Ajv2020 from "ajv/dist/2020";
import { validateJsonSchemaSubset } from "@semio-tech/schema-validator-ts";
import { readFileSync } from "node:fs";
import { ManualPluginSuppression } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/manual-suppression.ts";
import { stagePluginReplacements } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/plugin-reload.ts";
import cases from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/plugin-reload-suppression.cases.json";
import schema from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/plugin-reload-suppression.schema.json";

assert.equal(new Ajv2020({ strict: true }).validate(schema, cases), true);
assert.deepEqual(validateJsonSchemaSubset(schema, cases), []);
const worker = readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/🟦️.ts", "utf8");
assert.ok(worker.includes("else if (admissionId === undefined) manualPluginSuppression.requireSelected(id, selected)"));
assert.ok(worker.includes("manualPluginSuppression.committed(id, true)"));
const db = new Database(":memory:");
try {
  const oracle = db.query("SELECT CASE WHEN ?1 = 1 AND ?2 = 0 THEN 1 ELSE 0 END AS refused");
  for (const scenario of cases) {
    const policy = new ManualPluginSuppression(), prepared: string[] = [], published: string[] = [], disposed: string[] = [];
    for (const id of scenario.suppressed) policy.retired(id);
    const selected = new Set(scenario.selected);
    const refused = (oracle.get(Number(policy.contains("b")), Number(selected.has("b"))) as { refused: number }).refused === 1;
    assert.equal(scenario.outcome === "refused", refused, scenario.name);
    const ports = {
      admit: (id: string) => policy.requireSelected(id, selected),
      prepare: async (id: string) => { prepared.push(id); return { generationId: "g", bridge: id, dependencies: id === "a" ? ["b"] : [], publish: () => id, dispose: async () => { disposed.push(id); } }; },
      publishBatch: (ordered: readonly { replacement: { publish(): string } }[]) => ordered.map(({ replacement }) => replacement.publish()),
      replace: (id: string) => { published.push(id); policy.committed(id, selected.has(id)); return undefined; },
      dispose: async () => {}, release: () => {}, report: (error: unknown) => { throw error; },
    };
    if (refused) {
      await assert.rejects(stagePluginReplacements(scenario.selected, ports, new AbortController().signal), /suppressed-prerequisite/);
      assert.deepEqual(prepared, ["a"]); assert.deepEqual(disposed, ["a"]); assert.deepEqual(published, []);
    } else {
      const lease = await stagePluginReplacements(scenario.selected, ports, new AbortController().signal);
      if (scenario.outcome === "cancelled") lease.cancel(); else lease.commit();
    }
    assert.deepEqual(scenario.suppressed.filter(id => policy.contains(id)), scenario.remaining, scenario.name);
  }
  console.log("actual staged closure, cancellation and suppression agree with SQLite");
} finally { db.close(); }
