import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { Client } from "@modelcontextprotocol/sdk/client/index.js";
import { StdioClientTransport } from "@modelcontextprotocol/sdk/client/stdio.js";
import { ToolListChangedNotificationSchema } from "@modelcontextprotocol/sdk/types.js";

const generated = join(import.meta.dirname, "🗑️generated");
mkdirSync(generated, { recursive: true });
const folder = mkdtempSync(join(generated, "coverage-census-"));
const config = JSON.parse(readFileSync(".mcp.json", "utf8")).mcpServers.semio;
const registryPath = config.args[config.args.indexOf("--catalog") + 1];
const registry = JSON.parse(readFileSync(join(registryPath, "🔌️plugins.json"), "utf8"));
const nativeRegistry = JSON.parse(readFileSync(join(registryPath, "🦀️catalog.json"), "utf8")).plugins;
assert.deepEqual(registry.map(row => row.pluginId).sort(), nativeRegistry.map(row => row.pluginId).sort());
const argumentsCopy = [...config.args];
argumentsCopy[argumentsCopy.indexOf("--folder") + 1] = folder;
const binary = process.env.SEMIO_CENSUS_NATIVE_BINARY;
const driverPolicy = join(argumentsCopy[argumentsCopy.indexOf("--operation-policy") + 1], "..", "🏛️host-driver-policy.json");
const args = binary ? ["stdio", ...argumentsCopy.slice(argumentsCopy.indexOf("--folder")), "--no-bridge", "--host-driver-policy", driverPolicy] : argumentsCopy;
const env = { ...process.env, ...config.env };
if (binary) env.SEMIO_PLUGIN_CATALOG = resolve(registryPath);
const client = new Client({ name: "semio-coverage-census", version: "1.0.0" });
const ready = Promise.withResolvers();
client.setNotificationHandler(ToolListChangedNotificationSchema, async () => ready.resolve());
const transport = new StdioClientTransport({ command: binary ?? config.command, args, env, stderr: "pipe" });
transport.stderr?.on("data", data => process.stderr.write(data));
const options = { timeout: 125_000 };

async function page(arguments_) {
  const result = await client.callTool({ name: "capabilities_search", arguments: arguments_ }, undefined, options);
  assert(!result.isError, JSON.stringify(result.structuredContent));
  assert(Array.isArray(result.structuredContent?.results));
  return result.structuredContent;
}

try {
  await client.connect(transport, options);
  let discovery = await client.listTools(undefined, options);
  if (!discovery.tools.length && client.getServerVersion()?.version === "warming") {
    const timeout = setTimeout(() => ready.reject(Error("No Semio tool publication arrived")), 120_000);
    try { await ready.promise; } finally { clearTimeout(timeout); }
    discovery = await client.listTools(undefined, options);
  }
  assert.equal(client.getServerVersion()?.name, "semio");
  assert(discovery.tools.some(tool => tool.name === "capabilities_search"));
  const catalog = await client.readResource({ uri: "semio://capability" }, options);
  const projection = JSON.parse(catalog.contents[0].text);
  const expectedTotal = projection.entries.length + new Set(projection.omitted).size;
  const seen = new Map(), cursors = new Set();
  let cursor;
  do {
    const reply = await page({ query: "", limit: 100, ...(cursor ? { cursor } : {}) });
    assert.equal(reply.total, expectedTotal, "search and resource must describe the same catalog census");
    for (const hit of reply.results) {
      assert(!seen.has(hit.capabilityId), `Duplicate capability ${hit.capabilityId}`);
      seen.set(hit.capabilityId, hit);
    }
    cursor = reply.nextCursor;
    if (cursor) {
      assert(!cursors.has(cursor), "A cursor may continue exactly once");
      cursors.add(cursor);
    }
  } while (cursor);
  assert.equal(seen.size, expectedTotal);
  for (const entry of projection.entries) assert(seen.has(entry.id), entry.id);
  const describeLimit = process.argv.includes("--describe") ? seen.size : 0;
  const ids = [...seen.keys()];
  assert.deepEqual(ids, [...ids].sort((a, b) => Buffer.compare(Buffer.from(a), Buffer.from(b))));
  const kinds = new Map();
  let withExamples = 0;
  for (let offset = 0; offset < describeLimit; offset += 8) {
    await Promise.all(ids.slice(offset, offset + 8).map(async capabilityId => {
      const result = await client.callTool({ name: "capabilities_describe", arguments: { capabilityId } }, undefined, options);
      const definition = result.structuredContent;
      assert(!result.isError && definition?.id === capabilityId, capabilityId);
      assert.equal(definition.owner.pluginId ?? definition.owner.extensionId ?? definition.owner.kind, seen.get(capabilityId).pluginId, capabilityId);
      kinds.set(definition.kind, (kinds.get(definition.kind) ?? 0) + 1);
      if (definition.examples.length) withExamples++;
    }));
  }
  const counts = new Map(registry.map(row => [row.pluginId, 0]));
  const unknown = new Set();
  for (const hit of seen.values()) {
    if (!hit.pluginId) continue;
    if (counts.has(hit.pluginId)) counts.set(hit.pluginId, counts.get(hit.pluginId) + 1);
    else unknown.add(hit.pluginId);
  }
  for (const [owner, count] of counts) {
    const filtered = await page({ query: " ", owner, limit: 1 });
    assert.equal(filtered.total, count, owner);
    for (const hit of filtered.results) assert.equal(hit.pluginId, owner);
  }
  if (cursors.size) {
    const mismatchedScope = await client.callTool({ name: "capabilities_search", arguments: { query: "", owner: "gateway", cursor: [...cursors][0] } }, undefined, options);
    assert(mismatchedScope.isError, "a cursor must reject a different owner filter");
  }
  console.info(JSON.stringify({
    catalogHash: projection.catalogHash,
    tools: discovery.tools.map(tool => tool.name).sort(),
    total: seen.size,
    pages: cursors.size + 1,
    describedByKind: Object.fromEntries([...kinds].sort()),
    withExamples,
    byRegistryPlugin: Object.fromEntries([...counts].sort()),
    otherOwners: [...unknown].sort(),
  }, null, 2));
} finally {
  await client.close();
}
