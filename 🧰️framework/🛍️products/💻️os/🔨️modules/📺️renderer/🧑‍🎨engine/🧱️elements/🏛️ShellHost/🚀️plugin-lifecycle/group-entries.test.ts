import { expect, test } from "bun:test";
import Ajv from "ajv";
import { Database } from "bun:sqlite";
import fixtureSchema from "./group-entries.schema.json" with { type: "json" };
import cases from "./group-entries.cases.json";
import discoveries from "./group-discovery.cases.json";
import { availableGroupEntries, listGroupEntries, mergeDiscoveredGroupEntries, pluginGroupEntries } from "./group-entries.ts";

for (const row of discoveries) test(row.name, () => {
  expect(mergeDiscoveredGroupEntries(row.retained, row.source)).toEqual(row.expected);
});

test("the group vectors follow their authored schema", () => { expect(new Ajv().validate(fixtureSchema, cases)).toBe(true); });

const availableShape = new Ajv().compile({
  type: "array",
  items: { type: "object", required: ["pluginId","moduleUrl"], properties: { pluginId: { type: "string" }, moduleUrl: { type: "string" } } },
});

function projectGroup(row: (typeof cases)[number]) {
  const loaded = row.loaded.map(item => ({
    handle: { pluginId: item.pluginId },
    manifest: {
      tags: "tags" in item ? item.tags : undefined,
      dependencies: "dependencies" in item ? item.dependencies : undefined,
    },
    ...("catalogModule" in item ? { catalogModule: item.catalogModule } : {}),
  }));
  const retained = mergeDiscoveredGroupEntries(row.retained, row.discovered ?? []);
  return pluginGroupEntries(row.catalog, retained, loaded, new Map(row.loaded.map(({ pluginId, moduleUrl }) => [pluginId, moduleUrl])));
}

for (const row of cases) {
  test(row.name, () => {
    const rows = projectGroup(row);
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
      const entries = projectGroup(row);
      const live = row.loaded.filter(entry => !("catalogModule" in entry));
      const oracle = database.query(`
        WITH
          retained AS (SELECT value ->> '$.pluginId' id, value ->> '$.moduleUrl' url, value ->> '$.tags' tags FROM json_each(?2)),
          discovered AS (SELECT value ->> '$.pluginId' id, value ->> '$.moduleUrl' url, value ->> '$.tags' tags FROM json_each(?3)),
          source AS (
            SELECT *, url || CASE WHEN instr(url, '?') THEN '&v=' ELSE '?v=' END stamp_prefix FROM discovered
          ),
          candidates AS (
            SELECT value ->> '$.pluginId' id, value ->> '$.tags' tags, 0 precedence FROM json_each(?1)
            UNION ALL SELECT id, tags, 1 FROM retained
            UNION ALL
            SELECT source.id, coalesce(source.tags, retained.tags), 2
            FROM source
            LEFT JOIN retained ON retained.id = source.id AND (
              retained.url = source.url
              OR (instr(retained.url, source.stamp_prefix) = 1
                AND length(retained.url) > length(source.stamp_prefix)
                AND substr(retained.url, length(source.stamp_prefix) + 1) NOT GLOB '*[^0-9]*')
            )
            UNION ALL SELECT value ->> '$.pluginId', value ->> '$.tags', 3 FROM json_each(?4)
          ),
          ranked AS (SELECT id, tags, row_number() OVER (PARTITION BY id ORDER BY precedence DESC) rank FROM candidates)
        SELECT id, tags FROM ranked WHERE rank = 1 ORDER BY id
      `).all(JSON.stringify(row.catalog), JSON.stringify(row.retained), JSON.stringify(row.discovered ?? []), JSON.stringify(live)) as { id: string; tags: string | null }[];
      expect(entries.map(entry => ({ id: entry.pluginId, tags: entry.tags ?? null })).sort((a,b) => a.id.localeCompare(b.id))).toEqual(oracle.map(entry => ({ id: entry.id, tags: entry.tags === null ? null : JSON.parse(entry.tags) })));
    }
  } finally { database.close(); }
});
