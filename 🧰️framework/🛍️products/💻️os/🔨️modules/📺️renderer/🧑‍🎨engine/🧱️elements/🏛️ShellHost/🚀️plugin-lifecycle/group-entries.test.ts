import { expect,test } from "bun:test";
import Ajv from "ajv";
import { Database } from "bun:sqlite";
import fixtureSchema from "./group-entries.schema.json" with { type: "json" };
import cases from "./group-entries.cases.json";
import { availableGroupEntries, listGroupEntries, mergeDiscoveredGroupEntries, pluginGroupEntries } from "./group-entries.ts";

test("the group vectors follow their authored schema", () => { expect(new Ajv().validate(fixtureSchema, cases)).toBe(true); });

const availableShape = new Ajv().compile({
  type: "array",
  items: { type: "object", required: ["pluginId","moduleUrl"], properties: { pluginId: { type: "string" }, moduleUrl: { type: "string" } } },
});

for (const row of cases) {
  test(row.name, () => {
    const loaded = row.loaded.map(({ pluginId,tags,dependencies,...other }) => ({
      handle: { pluginId },
      manifest: { pluginId,tags,dependencies },
      ...('catalogModule' in other ? { catalogModule: other.catalogModule } : {}),
    }));
    const retained = mergeDiscoveredGroupEntries(row.retained, row.discovered ?? []);
    const rows = pluginGroupEntries(row.catalog,retained,loaded as never,new Map(row.loaded.map(({ pluginId, moduleUrl }) => [pluginId, moduleUrl])));
    expect(rows).toEqual(row.expected);
    expect(availableShape(rows)).toBe(true);
  });
}

test("finds only an available exact id and honors cancellation after listing", async () => {
  const available = cases[0].catalog;
  const controller = new AbortController();
  const entries = await availableGroupEntries(async () => available, controller.signal);
  expect(entries.get(available[0]!.pluginId)).toEqual(available[0]);
  expect(entries.get("missing")).toBeUndefined();
  const duplicate = { ...available[0]!, moduleUrl: "/new" };
  expect(await listGroupEntries(async () => [available[0]!, duplicate], new AbortController().signal)).toEqual([available[0]!, duplicate]);
  expect((await availableGroupEntries(async () => [available[0]!, duplicate], new AbortController().signal)).get(duplicate.pluginId)).toEqual(duplicate);
  const cancelled = new AbortController(); cancelled.abort(); let called = false;
  await expect(availableGroupEntries(async () => { called = true; return available; }, cancelled.signal)).rejects.toMatchObject({name:"AbortError"});
  expect(called).toBe(false);
  await expect(availableGroupEntries(async () => { controller.abort(); return available; },controller.signal)).rejects.toMatchObject({name:"AbortError"});
});

test("a group entry lookup withdraws while the source listing is stalled", async () => {
  const controller = new AbortController();
  let resolve!: (entries: typeof cases[0]["catalog"]) => void;
  const listing = new Promise<typeof cases[0]["catalog"]>(accept => { resolve = accept; });
  const result = availableGroupEntries(() => listing,controller.signal);
  await Promise.resolve();
  controller.abort();
  await expect(result).rejects.toMatchObject({name:"AbortError"});
  resolve(cases[0].catalog);
});

test("SQLite independently confirms loaded tag precedence for local entries", () => {
  const database = new Database(":memory:");
  try {
    for (const row of cases) {
      const entries = pluginGroupEntries(row.catalog, mergeDiscoveredGroupEntries(row.retained, row.discovered ?? []), row.loaded.map(item => ({ handle: { pluginId: item.pluginId }, manifest: item, ...("catalogModule" in item ? { catalogModule: item.catalogModule } : {}) })) as never, new Map(row.loaded.map(({ pluginId, moduleUrl }) => [pluginId, moduleUrl])));
      const known = [...row.catalog, ...row.retained, ...(row.discovered ?? [])].map(entry => ({ id: entry.pluginId, tags: entry.tags ?? null }));
      const live = row.loaded.filter(entry => !("catalogModule" in entry)).map(entry => ({ id: entry.pluginId, tags: entry.tags ?? null }));
      const oracle = database.query(`
        WITH candidates AS (
          SELECT json_extract(value,'$.id') id, json_extract(value,'$.tags') tags, 0 precedence, key
          FROM json_each(?1) WHERE json_type(value,'$.tags') != 'null'
          UNION ALL
          SELECT json_extract(value,'$.id'), json_extract(value,'$.tags'), 1, key FROM json_each(?2)
        )
        SELECT id, (SELECT tags FROM candidates WHERE candidates.id = ids.id ORDER BY precedence DESC, key DESC LIMIT 1) tags
        FROM (SELECT DISTINCT json_extract(value,'$.id') id FROM json_each(?3)) ids ORDER BY id
      `).all(JSON.stringify(known), JSON.stringify(live), JSON.stringify(entries.map(entry => ({ id: entry.pluginId })))) as { id: string; tags: string | null }[];
      expect(entries.map(entry => ({ id: entry.pluginId, tags: entry.tags ?? null })).sort((a,b) => a.id.localeCompare(b.id))).toEqual(oracle.map(entry => ({ id: entry.id, tags: entry.tags === null ? null : JSON.parse(entry.tags) })));
    }
  } finally { database.close(); }
});
