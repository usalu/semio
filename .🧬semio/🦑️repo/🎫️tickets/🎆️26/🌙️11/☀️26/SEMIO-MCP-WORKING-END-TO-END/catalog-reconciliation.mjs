import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";

const isName = value => typeof value === "string" && value.length > 0;
const byId = (left, right) => Buffer.compare(Buffer.from(left.id), Buffer.from(right.id));

export function reconcileCatalog(inventory, catalog) {
  const { catalogHash, launch, entries } = catalog;
  assert(typeof catalogHash === "string" && /^[0-9a-f]{64}$/.test(catalogHash), "Expected catalog hash");
  assert(isName(launch), "Expected launch identity");
  assert(Array.isArray(entries), "Expected observed catalog entries");
  assert(Array.isArray(inventory.publishers), "Expected authored publishers");
  const observed = new Map();
  for (const { id, owner } of entries) {
    assert(isName(id) && (owner === null || isName(owner)), "Invalid observed catalog entry");
    assert(!observed.has(id), `Duplicate observed capability ${id}`);
    observed.set(id, owner);
  }
  const publishers = new Set();
  const authored = new Map();
  const commands = [];
  for (const { pluginId, commands: declared } of inventory.publishers) {
    assert(isName(pluginId) && Array.isArray(declared), "Publisher command inventory is incomplete");
    assert(!publishers.has(pluginId), `Duplicate publisher ${pluginId}`);
    publishers.add(pluginId);
    for (const { id, kind, appId, windowKindId, modeId } of declared) {
      assert(isName(id) && isName(kind), "Invalid authored command");
      assert(!authored.has(id) || authored.get(id) === pluginId, `Conflicting authored owners for ${id}`);
      authored.set(id, pluginId);
      const observedOwner = observed.get(id);
      const status = !observed.has(id) ? "absent" : observedOwner === pluginId ? "matched" : "owner-mismatch";
      commands.push({ id, pluginId, kind, status, ...(appId === undefined ? {} : { appId }), ...(windowKindId === undefined ? {} : { windowKindId }), ...(modeId === undefined ? {} : { modeId }), ...(observedOwner === undefined ? {} : { observedOwner }) });
    }
  }
  return {
    catalogHash,
    launch,
    configuredStaging: catalog.configuredStaging,
    servingPublication: catalog.servingPublication,
    registryEvidence: catalog.registryEvidence,
    authoredSources: inventory.publishers.map(({ pluginId, descriptorPath, descriptorSha256 }) => ({ pluginId, descriptorPath, descriptorSha256 })),
    commands: commands.sort(byId),
    otherCatalogEntries: entries.filter(({ id }) => !authored.has(id)).sort(byId),
  };
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  assert.equal(process.argv.length, 4, "Expected authored inventory and recorded SDK catalog paths");
  const [inventory, catalog] = process.argv.slice(2).map(path => JSON.parse(readFileSync(path, "utf8")));
  console.log(JSON.stringify(reconcileCatalog(inventory, catalog)));
}
