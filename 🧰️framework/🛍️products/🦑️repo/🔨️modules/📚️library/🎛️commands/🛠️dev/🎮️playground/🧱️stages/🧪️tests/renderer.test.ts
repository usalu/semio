import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import vectors from "./renderer.json" with { type: "json" };
import { selectRendererDeliveriesV1, runRendererDeliveryStagesV1, produceRendererDeliveryV1 } from "../🕸️renderer/🟦️.ts";
const deliveries = vectors.deliveries.map(id => ({id}));
test("missing deliveries follow the independent SQLite oracle in catalog order", () => {
  const db = new Database(":memory:");
  try {
    db.run("create table delivery (position integer, id text, present integer)");
    for (const row of vectors.cases) {
      db.run("delete from delivery");
      deliveries.forEach(({id}, position) => db.run("insert into delivery values (?, ?, ?)", [position, id, Number(row.present.includes(id))]));
      const oracle = db.query("select id from delivery where present = 0 and not (? = 1 and id = ?) order by position").all(Number(row.deferPuzzle), "puzzle").map((entry: any) => entry.id);
      expect(oracle, row.id).toEqual(row.expected);
      expect(selectRendererDeliveriesV1(deliveries, row.deferPuzzle, item => !row.present.includes(item.id)).map(item => item.id), row.id).toEqual(oracle);
    }
  } finally { db.close(); }
});
test("children await in catalog order and receive cancellation", async () => {
  const calls: string[] = [], controller = new AbortController();
  await runRendererDeliveryStagesV1(deliveries, false, () => true, controller.signal, async item => { calls.push("start:" + item.id); await Promise.resolve(); calls.push("end:" + item.id); });
  expect(calls).toEqual(deliveries.flatMap(item => ["start:" + item.id, "end:" + item.id]));
  controller.abort();
  await expect(runRendererDeliveryStagesV1(deliveries, false, () => true, controller.signal, async () => {})).rejects.toThrow();
});
test("the admitted child rejects unknown and deferred ids and rechecks publication", async () => {
  const calls: string[] = [];
  await expect(produceRendererDeliveryV1(deliveries, "unknown", false, () => true, async item => { calls.push(item.id); })).rejects.toThrow();
  await expect(produceRendererDeliveryV1(deliveries, "puzzle", true, () => true, async item => { calls.push(item.id); })).rejects.toThrow();
  expect(await produceRendererDeliveryV1(deliveries, "surface", false, () => false, async item => { calls.push(item.id); })).toBe(false);
  expect(await produceRendererDeliveryV1(deliveries, "surface", false, () => true, async item => { calls.push(item.id); })).toBe(true);
  expect(calls).toEqual(["surface"]);
});
