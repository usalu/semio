import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { validateTrustedPluginModuleIndexV1 } from "@semio-tech/plugin-registry/deployment/schema";
import { assertLiveStdioCatalogIndexV1 } from "../../../../../../../🌎️hub/🧪️tests/🔄️catalog-live/📋️index/🟦️.ts";
import { LIVE_STDIO_CATALOG_SELECTIONS } from "../../../../../../../🌎️hub/🧪️tests/🔄️catalog-live/🟦️.ts";
import roster from "../../../../../../../🌎️hub/🧩️compositions/🗄️stdio/🧩️composition/🔣️.json" with { type: "json" };
import cases from "./hub-live-index-cases.json" with { type: "json" };

const digest = "a".repeat(64);
const database = new Database(":memory:");
const oracle = database.query<{ accepted: number }, [string, string]>(`
  with headers as (select value as row from json_each(?1, '$.modules')),
  expected as (select value as id from json_each(?2))
  select (
    (select count(*) from headers) = (select count(*) from expected)
    and not exists (select 1 from expected e where not exists (
      select 1 from headers h where h.row ->> 'pluginId' = e.id and h.row ->> 'packageId' = 'semio:' || e.id))
    and not exists (select 1 from headers where (row ->> 'pluginId' like 'stdio%') <> exists (
      select 1 from json_each(row, '$.tags') where value = 'stdio'))
    and not exists (select 1 from headers where (row ->> 'pluginId' = 'stdio-office') <> exists (
      select 1 from json_each(row, '$.tags') where value = 'spreadsheets'))
    and not exists (select 1 from headers where
      (row ->> 'pluginId' in ('stdio-video', 'animate')) <> exists (select 1 from json_each(row, '$.tags') where value = 'video')
      or (row ->> 'pluginId' = 'stdio-semio') <> exists (select 1 from json_each(row, '$.tags') where value = 'semio-artifacts')
      or (row ->> 'pluginId' in ('bim', 'block', 'cad', 'demonstrator', 'fem', 'gis', 'lowpoly', 'procedural', 'process', 'puzzle', 'remodel', 'stdio-bim', 'stdio-cad', 'stdio-mesh', 'wfc')) <> exists (select 1 from json_each(row, '$.tags') where value = '3d-artifacts'))
    and not exists (select 1 from headers where row ->> 'pluginId' like 'stdio-%' and not exists (
      select 1 from json_each(row, '$.dependencies') where value ->> 'pluginId' = 'stdio' and value ->> 'version' = '=1.0.0'))
  ) as accepted
`);
try {
  const liveSelections = LIVE_STDIO_CATALOG_SELECTIONS.map(selection => selection.split(",").sort());
  const stdioOwners = new Set(roster.owners.map(owner => owner.id));
  assert.deepEqual(new Set(liveSelections.flat().filter(id => id === "stdio" || id.startsWith("stdio-"))), stdioOwners);
  for (const [generation, selection] of liveSelections.entries()) {
    const example = cases.find(row => "liveGeneration" in row && row.liveGeneration === generation);
    assert.deepEqual(selection, example?.selection, "actual Hub selection must match the verified fixture");
  }
  assert.deepEqual(liveSelections[0]!.filter(id => liveSelections[1]!.includes(id)), ["gis", "stdio"]);
  for (const row of cases) {
    const ids = row.selection;
    const selection = ids.map(pluginId => ({ pluginId, componentPackageId: "semio:" + pluginId }));
    const modules = row.ids.map(pluginId => {
      const pin = (row.pins as Record<string, string>)[pluginId];
      return {
        pluginId, packageId: "semio:" + (("foreignPackage" in row && row.foreignPackage) && pluginId === "stdio-office" ? "outside" : pluginId),
        tags: (row.tags as Record<string, string[]>)[pluginId] ?? [], version: "1.0.0",
        dependencies: pin ? [{ pluginId: "stdio", version: pin }] : [],
        componentSha256: digest, descriptorByteSha256: digest, receiptSha256: digest, dialectArtifactKinds: [],
        extendsPluginId: null, bundleSha256: digest, bundleByteLength: 100, entry: "plugin.mjs",
      };
    });
    const envelope = { schema: "semio.os.plugin-module-index/v1", generationId: digest, modules };
    const check = () => assertLiveStdioCatalogIndexV1(validateTrustedPluginModuleIndexV1(envelope), selection);
    if (row.accept) assert.doesNotThrow(check, row.name);
    else assert.throws(check, row.name);
    assert.equal(Boolean(oracle.get(JSON.stringify(envelope), JSON.stringify(ids))?.accepted), row.accept, row.name);
  }
  console.log(`PASS ${cases.length} live Hub index roster, tag, package and pin cases against SQLite`);
} finally {
  database.close();
}
