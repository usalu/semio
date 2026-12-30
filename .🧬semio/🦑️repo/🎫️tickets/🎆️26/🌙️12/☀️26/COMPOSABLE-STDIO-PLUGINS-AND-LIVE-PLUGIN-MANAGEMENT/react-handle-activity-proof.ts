import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import cases from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧩️module-loader/activity.cases.json";
import { createPluginActivity, pluginHandleHasActiveWorkV1 as sourceBusy } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧩️module-loader/activity.ts";
import { onPluginHandleWorkIdleV1, pluginHandleHasActiveWorkV1 as groupBusy } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧩️module-loader/🟦️.ts";

const db = new Database(":memory:");
const oracle = db.query("SELECT ?1 > 0 OR ?2 > 0 AS active");
try {
  for (const row of cases) {
    const handle = {} as Parameters<typeof groupBusy>[0];
    let instances = row.instances;
    const track = createPluginActivity(handle, () => instances > 0);
    const requests = Array.from({ length: row.requests }, () => Promise.withResolvers<void>());
    const pending = requests.map(request => track(() => request.promise));
    const active = Boolean((oracle.get(row.instances, row.requests) as { active: number }).active);
    assert.equal(active, row.active, row.name);
    assert.equal(sourceBusy(handle), active, row.name);
    assert.equal(groupBusy(handle), active, row.name);
    let wakes = 0;
    onPluginHandleWorkIdleV1(handle, () => { wakes++; });
    instances = 0;
    track.settled();
    for (const request of requests) request.resolve();
    await Promise.all(pending);
    assert.equal(groupBusy(handle), false, row.name);
    assert.equal(sourceBusy(handle), false, row.name);
    assert.equal(wakes, Number(active), row.name);
  }
  console.log("Both React activity entrypoints observe one handle with SQLite-backed vectors");
} finally {
  db.close();
}
