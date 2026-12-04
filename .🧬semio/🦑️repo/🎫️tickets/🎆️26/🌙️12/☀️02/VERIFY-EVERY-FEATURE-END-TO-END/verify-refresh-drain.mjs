import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { createRefreshUi } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧩️module-loader/🟦️.ts";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧪️tests/🧫️fixtures/🔄️surface-refresh.json";

const { instance, window, body } = fixture.commandHandoff;
const database = new Database(":memory:");
const reference = database.query("SELECT CASE WHEN ? = 'more-work' THEN json_array('project','drain') ELSE json_array('project') END AS steps");
try {
  for (const { status, order } of fixture.operationHandoff) {
    const actorId = "surface-refresh-operation#" + status;
    const steps = [];
    const result = { uiPatches: [], effects: [], nextWake: null, status: { tag: status } };
    const activation = { actorId, assertActive: () => undefined, turn: async () => result };
    const refresh = createRefreshUi({
      shardClient: { captureActorActivation: () => activation },
      state: { eventSeq: 0 },
      documentBindings: new Map(),
      uiSurfaceByInstance: new Map([[instance, new Map([[instance + ":" + window, { view: { root: 1 } }]])]]),
      appIdByInstance: new Map(),
      manifest: { apps: [] },
    }, {
      requireActorId: () => actorId,
      submitTurn: async () => result,
    }, {
      acceptUiPatches: () => [],
      explainUiIntakeFailure: (_instance, _surfaces, failure) => failure,
      ownedUiRefreshResponse: async () => { steps.push("project"); return {}; },
    }, {
      routeHostEffects: (_instance, effects) => effects,
    }, async receiver => {
      assert.equal(receiver, instance);
      steps.push("drain");
    });
    await refresh(instance, {
      viewState: { locale: "en", terminology: "reuse", windowInstances: [{ id: window, windowKindId: body }] },
      windows: [{ key: window, bodyKey: body }],
    });
    assert.deepEqual(order, JSON.parse(reference.get(status).steps), "neutral case matches SQLite");
    assert.deepEqual(steps, order, "production refresh handoff for " + status);
    console.log(status, steps.join(", "));
  }
} finally {
  database.close();
}
