import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { createGestureSampleLaneV1 } from "../🟦️.ts";
import fixture from "./pointer-batch.json" with { type: "json" };

test.each(fixture.cases)("$id coalesced pointer batch", (row) => {
  const oracle = new Database(":memory:");
  try {
    const batches = oracle.query(`
      with samples as (
        select key as sequence, value as sample
        from json_each(?1)
        where ?3 = 'split' or key >= json_array_length(?1) - ?2
      )
      select json_group_array(sample order by sequence) as samples
      from samples
      group by case when ?3 = 'split' then sequence / ?2 else 0 end
      order by min(sequence)
    `).all(JSON.stringify(row.samples), row.maxBatch, row.overflow) as { samples: string }[];
    expect(batches.map(({ samples }) => JSON.parse(samples))).toEqual(row.batches);
    const sent: (readonly number[])[] = [];
    const lane = createGestureSampleLaneV1<number, null>({
      maxBatch: row.maxBatch,
      overflow: () => row.overflow === "newest" ? "newest" : "split",
      send: (packet) => {
        if (packet.phase === "live") sent.push(packet.samples);
      },
    });
    lane.offerBatch(row.samples);
    expect(sent).toEqual(row.batches);
    expect(lane.owed()).toBe(0);
  } finally { oracle.close(); }
});

test("coalesced moves preserve gesture and release order behind a pending press", async () => {
  const outstandingPress = Promise.withResolvers<void>();
  const settled = Promise.withResolvers<void>();
  const sent: (string | readonly number[])[] = [];
  const lane = createGestureSampleLaneV1<number, null>({
    send: (packet) => {
      sent.push(packet.phase === "live" ? packet.samples : packet.phase);
      expect(packet.gestureId).toBe(42);
      if (packet.phase === "begin") return outstandingPress.promise;
    },
  });
  lane.begin(42, 0, null);
  lane.offerBatch([1, 2, 3]);
  lane.end(4, null);
  lane.after(() => { settled.resolve(); });
  expect(sent).toEqual(["begin"]);
  outstandingPress.resolve();
  await settled.promise;
  expect(sent).toEqual(["begin", [1, 2, 3], "end"]);
  expect(lane.activeGesture()).toBeNull();
});
