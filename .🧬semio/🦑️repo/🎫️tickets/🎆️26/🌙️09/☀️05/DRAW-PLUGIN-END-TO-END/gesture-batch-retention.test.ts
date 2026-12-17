/** 🖱️ Tests the two pointer batching policies against the neutral gesture fixture. */
import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { test } from "bun:test";
import { resolve } from "node:path";

import { createGestureSampleLaneV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎯️input-ledger/🟦️.ts";
const fixture = await Bun.file(resolve(import.meta.dir, "gesture-batch-retention.json")).json() as {
  cases: Array<{ mode: "lossless" | "newest"; limit: number; count: number }>;
};

for (const { mode, limit, count } of fixture.cases) {
  test(`${mode} retains the expected ordered samples with capacity ${limit} and ${count} offers`, async () => {
    using db = new Database(":memory:", { strict: true });
    db.exec("create table points(sample integer primary key)");
    const insert = db.prepare("insert into points values (?)");
    const press = Promise.withResolvers<void>();
    const sent: Array<{ phase: string; samples?: readonly number[] }> = [];
    const lane = createGestureSampleLaneV1<number, object>({
      maxBatch: limit,
      ...(mode === "newest" ? { overflow: "newest" as const } : {}),
      send(event) {
        sent.push(event);
        return event.phase === "begin" ? press.promise : undefined;
      },
    });
    lane.begin(1, 0, {});
    for (let sample = 1; sample <= count; sample += 1) {
      insert.run(sample);
      lane.offer(sample);
    }
    lane.end(count + 1, {});
    assert.equal(sent.length, 1);
    const drained = Promise.withResolvers<void>();
    lane.after(() => drained.resolve());
    press.resolve();
    await drained.promise;

    const expected = mode === "newest"
      ? db.query("select sample from (select sample from points order by sample desc limit ?) order by sample").all(limit)
      : db.query("select sample from points order by sample").all();
    const batches = sent.filter(event => event.phase === "live");
    assert.deepEqual(batches.flatMap(event => event.samples ?? []), expected.map(row => (row as { sample: number }).sample));
    assert(batches.every(event => event.samples !== undefined && event.samples.length <= limit));
    assert.equal(sent[0]?.phase, "begin");
    assert.equal(sent.at(-1)?.phase, "end");
    if (mode === "newest") assert.equal(batches.length, 1);
  });
}
