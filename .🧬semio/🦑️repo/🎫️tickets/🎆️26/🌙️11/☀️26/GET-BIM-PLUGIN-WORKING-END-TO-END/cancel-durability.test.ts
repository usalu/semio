import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import vectors from "./cancel-durability.vectors.json";
import { assertUnchangedElements, keyboardCancel, observeImportProgressV1 } from "./cancel-durability.mjs";

test("equal counts cannot hide changed properties or element identity", () => {
  expect(() => assertUnchangedElements(vectors.before, vectors.before)).not.toThrow();
  expect(() => assertUnchangedElements(vectors.before, vectors.changed)).toThrow();
  expect(() => assertUnchangedElements(vectors.before, vectors.replaced)).toThrow();
  expect(() => assertUnchangedElements([], [])).toThrow();
});

test("keyboard traversal requires reachability and visible focus before activation", async () => {
  const keys: string[] = [];
  await keyboardCancel({press: async (key: string) => { keys.push(key); }, focused: async () => keys.length === 2, visibleFocus: async () => true});
  expect(keys).toEqual(["Tab", "Tab", "Enter"]);
  await expect(keyboardCancel({press: async () => {}, focused: async () => false, visibleFocus: async () => true, maxTabs: 2})).rejects.toThrow();
  await expect(keyboardCancel({press: async () => {}, focused: async () => true, visibleFocus: async () => false})).rejects.toThrow();
});

test("the visible import progress must advance through three percentage values", async () => {
  using db = new Database(":memory:");
  const oracle = db.query(`
    with samples as (
      select key as n, value, type from json_each(?)
    ), numeric as (
      select n, cast(value as integer) as percent from samples
      where type = 'text' and value = printf('%d', cast(value as integer))
        and cast(value as integer) between 0 and 100
    ), advances as (
      select percent from numeric latest
      where not exists (select 1 from numeric prior where prior.n < latest.n and prior.percent >= latest.percent)
      order by n limit 3
    )
    select case when (select count(*) from advances) = 3
      and (select count(*) from numeric) = (select count(*) from samples where type <> 'null')
      then json_group_array(percent) else null end as result from advances
  `);
  for (const { name, samples, expected } of vectors.progress) {
    const row = oracle.get(JSON.stringify(samples)) as { result: string | null };
    expect(row.result === null ? null : JSON.parse(row.result)).toEqual(expected);
    let next = 0;
    const pending = observeImportProgressV1({
      read: async () => samples[next++] ?? null, wait: async () => {}, polls: samples.length,
    });
    if (expected) expect(await pending).toEqual(expected);
    else await expect(pending, name).rejects.toThrow();
  }
});
