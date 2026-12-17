import assert from "node:assert/strict";
import { createHash, randomUUID } from "node:crypto";
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { createInterface } from "node:readline";
import { Client } from "@modelcontextprotocol/sdk/client/index.js";
import { StdioClientTransport } from "@modelcontextprotocol/sdk/client/stdio.js";
import { ToolListChangedNotificationSchema } from "@modelcontextprotocol/sdk/types.js";
import { awaitCatalogPublication, catalogNotifications } from "./census-publication.mjs";
import { runGuestMutation } from "./stock-command-journeys.mjs";
import { runProbeJob } from "./probe-job-journey.mjs";
import { collectSdkSurface, verifySdkSurface } from "./sdk-current-surface.mjs";
import { readServingPublication } from "./serving-publication.mjs";

const generated = join(import.meta.dirname, "🗑️generated");
mkdirSync(generated, { recursive: true });
const folder = mkdtempSync(join(generated, "coverage-census-"));
const config = JSON.parse(readFileSync(".mcp.json", "utf8")).mcpServers.semio;
const registryPath = config.args[config.args.indexOf("--catalog") + 1];
const registryFiles = [join(registryPath, "🔌️plugins.json"), join(registryPath, "🦀️catalog.json")];
const digest = value => createHash("sha256").update(value).digest("hex");
const argumentsCopy = [...config.args];
argumentsCopy[argumentsCopy.indexOf("--folder") + 1] = folder;
const binary = process.env.SEMIO_CENSUS_NATIVE_BINARY;
const retainCatalog = process.argv.includes("--retain-catalog");
const launch = binary ? "explicit-native" : retainCatalog ? "configured-retained-catalog" : "stock-config";
assert(!binary || !retainCatalog, "Select an explicit native binary or the retained catalog launcher");
if (retainCatalog) {
  const flag = argumentsCopy.indexOf("--catalog-target");
  assert(flag >= 0);
  argumentsCopy.splice(flag, 2);
}
const readyTimeout = Number(process.env.SEMIO_CENSUS_READY_TIMEOUT_MS ?? 120_000);
assert(Number.isSafeInteger(readyTimeout) && readyTimeout > 0 && readyTimeout < 2 ** 31);
const operationPolicy = argumentsCopy[argumentsCopy.indexOf("--operation-policy") + 1];
const driverPolicy = join(operationPolicy, "..", "🏛️host-driver-policy.json");
const stagePolicy = JSON.parse(readFileSync(join(operationPolicy, "..", "..", "📡️stdio", "🚪️gateway", "🧬️schema", "🔣️.json"), "utf8")).definitions.ConfiguredStaging.const;
const args = binary ? ["stdio", ...argumentsCopy.slice(argumentsCopy.indexOf("--folder")), "--no-bridge", "--host-driver-policy", driverPolicy] : argumentsCopy;
const env = { ...process.env, ...config.env };
if (binary) env.SEMIO_PLUGIN_CATALOG = resolve(registryPath);
else for (const name of ["SEMIO_OS_MCP_BIN", "SEMIO_MCP_COMPONENT_MODELS"]) {
  assert(env[name] === undefined, `Clear ${name} to measure the stock configuration`);
}
const client = new Client({ name: "semio-coverage-census", version: "1.0.0" });
const notifications = catalogNotifications();
client.setNotificationHandler(ToolListChangedNotificationSchema, async () => notifications.changed());
client.onclose = () => notifications.failed("Semio MCP transport closed before catalog publication");
const transport = new StdioClientTransport({ command: binary ?? config.command, args, env, stderr: "pipe" });
transport.stderr?.on("data", data => process.stderr.write(data));
let servingPublication;
let configuredStaging = false;
if (!binary && transport.stderr) {
  const lines = createInterface({ input: transport.stderr });
  lines.on("line", line => {
    const receipt = readServingPublication(line);
    if (receipt) servingPublication = receipt;
    if (line === stagePolicy.readyLine) {
      configuredStaging = true;
      notifications.changed();
    }
    if (line === stagePolicy.failedLine || /^\[semio-os-mcp\] (?:unavailable|refresh failed): staging exited with status \d+$/u.test(line)) notifications.failed(line);
  });
}
const options = { timeout: 125_000 };

async function page(arguments_) {
  const result = await client.callTool({ name: "capabilities_search", arguments: arguments_ }, undefined, options);
  assert(!result.isError, JSON.stringify(result.structuredContent));
  assert(Array.isArray(result.structuredContent?.results));
  return result.structuredContent;
}

async function observeCatalog() {
  if (!binary && !configuredStaging) return {waiting: "configured staging has not reached the serving native process"};
  const discovery = await client.listTools(undefined, options);
  if (!discovery.tools.some(tool => tool.name === "capabilities_search")) return {waiting: "discovery is warming"};
  const context = await client.callTool({ name: "context_resolve", arguments: { locale: "en" } }, undefined, options);
  assert(context.isError !== true, JSON.stringify(context.structuredContent));
  assert.match(context.structuredContent?.catalogHash ?? "", /^[0-9a-f]{64}$/u);
  const catalog = await client.readResource({ uri: "semio://capability" }, options);
  const projection = JSON.parse(catalog.contents[0].text);
  const expectedTotal = projection.entries.length + new Set(projection.omitted).size;
  if (projection.catalogHash !== context.structuredContent.catalogHash) return {waiting: "context and discovery have different catalog identities"};
  const first = await page({query: "", limit: 100});
  if (expectedTotal === 0 || first.total !== expectedTotal || first.results.length === 0) {
    return {waiting: `blank search returned ${first.total} for a resource with ${expectedTotal} entries`};
  }
  return {value: {discovery, context, projection, expectedTotal, first}};
}

try {
  const startup = performance.now();
  await client.connect(transport, options);
  assert.equal(client.getServerVersion()?.name, "semio");
  const publication = binary ? await observeCatalog() : {value: await awaitCatalogPublication(notifications, readyTimeout, observeCatalog)};
  assert(publication.value, publication.waiting);
  const {context, projection, expectedTotal, first} = publication.value;
  const servingAtDiscovery = servingPublication;
  const registryBytes = registryFiles.map(path => readFileSync(path));
  const registryDigests = registryBytes.map(digest);
  const [registry, nativeCatalog] = registryBytes.map(bytes => JSON.parse(bytes.toString("utf8")));
  const nativeRegistry = nativeCatalog.plugins;
  assert.deepEqual(registry.map(row => row.pluginId).sort(), nativeRegistry.map(row => row.pluginId).sort());
  const surface = await collectSdkSurface(client, options);
  if (!binary || process.argv.includes("--verify-current-surface")) verifySdkSurface(surface);
  const search = performance.now();
  const seen = new Map(), cursors = new Set();
  let cursor;
  do {
    const reply = cursor ? await page({ query: "", limit: 100, cursor }) : first;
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
  const describe = performance.now();
  const describeLimit = process.argv.includes("--describe") ? seen.size : 0;
  const describeWidth = process.argv.includes("--serial") ? 1 : 8;
  const ids = [...seen.keys()];
  assert.deepEqual(ids, [...ids].sort((a, b) => Buffer.compare(Buffer.from(a), Buffer.from(b))));
  const catalogIds = process.argv.includes("--record-catalog") ? join(folder, "catalog-ids.json") : undefined;
  const kinds = new Map();
  let withExamples = 0;
  for (let offset = 0; offset < describeLimit; offset += describeWidth) {
    await Promise.all(ids.slice(offset, offset + describeWidth).map(async capabilityId => {
      const result = await client.callTool({ name: "capabilities_describe", arguments: { capabilityId } }, undefined, options);
      const definition = result.structuredContent;
      assert(!result.isError && definition?.id === capabilityId, capabilityId);
      assert.equal(definition.owner.pluginId ?? definition.owner.extensionId ?? definition.owner.kind, seen.get(capabilityId).pluginId, capabilityId);
      kinds.set(definition.kind, (kinds.get(definition.kind) ?? 0) + 1);
      if (definition.examples.length) withExamples++;
    }));
    const finished = Math.min(offset + describeWidth, describeLimit);
    if (finished % 256 === 0 || finished === describeLimit) {
      console.error(`Described ${finished}/${describeLimit} capabilities (${Math.round((performance.now() - describe) / 1000)} s)`);
    }
  }
  const ownership = performance.now();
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
  const firstSearch = await page({ query: "capabilities", limit: 1 });
  assert.equal(firstSearch.results.length, 1);
  assert.equal(typeof firstSearch.nextCursor, "string", "nonblank search must expose a continuation");
  const secondSearch = await page({ query: "capabilities", limit: 1, cursor: firstSearch.nextCursor });
  assert.equal(secondSearch.total, firstSearch.total);
  assert.equal(secondSearch.results.length, 1);
  assert.notEqual(secondSearch.results[0].capabilityId, firstSearch.results[0].capabilityId);
  const mismatchedQuery = await client.callTool({ name: "capabilities_search", arguments: { query: "note", limit: 1, cursor: firstSearch.nextCursor } }, undefined, options);
  assert.equal(mismatchedQuery.isError, true, "a cursor must reject a different nonblank query");
  assert.equal(mismatchedQuery.structuredContent?.code, "INPUT_INVALID");
  const journeys = [];
  for (const argument of process.argv.slice(2)) {
    if (!argument.startsWith("--journey=")) continue;
    const name = argument.slice("--journey=".length);
    const result = name === "probe-job" ? await runProbeJob(randomUUID(), (tool, arguments_) => client.callTool({ name: tool, arguments: arguments_ }, undefined, {timeout: 300_000}), uri => client.readResource({uri}, options)) : await runGuestMutation(name, randomUUID(), async (tool, arguments_) => {
      const reply = await client.callTool({ name: tool, arguments: arguments_ }, undefined, {timeout: 300_000});
      assert(!reply.isError, `${name}/${tool}: ${reply.structuredContent?.code ?? "tool error"}`);
      assert(reply.structuredContent, `${name}/${tool}: expected structured content`);
      return reply.structuredContent;
    });
    const after = await client.callTool({ name: "context_resolve", arguments: { locale: "en" } }, undefined, options);
    assert(!after.isError);
    assert.equal(after.structuredContent?.catalogHash, projection.catalogHash);
    journeys.push(result);
  }
  const finalContext = await client.callTool({ name: "context_resolve", arguments: { locale: "en" } }, undefined, options);
  assert(!finalContext.isError);
  assert.equal(finalContext.structuredContent?.catalogHash, projection.catalogHash);
  const servingReceipt = servingAtDiscovery === servingPublication ? servingPublication : undefined;
  if (process.argv.includes("--require-serving-publication")) assert(servingReceipt, "Expected one serving publication during the SDK census");
  assert.deepEqual(registryFiles.map(path => digest(readFileSync(path))), registryDigests, "Generated catalog registry files changed during the SDK census");
  const registryEvidence = Object.fromEntries(registryFiles.map((path, index) => [path, registryDigests[index]]));
  if (catalogIds) writeFileSync(catalogIds, JSON.stringify({
    catalogHash: projection.catalogHash,
    launch,
    configuredStaging,
    servingPublication: servingReceipt,
    registryEvidence,
    described: describeLimit,
    entries: ids.map(id => ({ id, owner: seen.get(id).pluginId ?? null })),
  }) + "\n", { flag: "wx" });
  console.info(JSON.stringify({
    launch,
    machineState: env.SEMIO_MACHINE_STATE_DIRECTORY === undefined ? "default" : "explicit",
    configuredBuildMode: env.SEMIO_BUILD_MODE ?? "launcher-default",
    contextChannel: context.structuredContent.channel,
    catalogHash: projection.catalogHash,
    servingPublication: servingReceipt,
    registryEvidence,
    configuredStaging,
    ...surface,
    total: seen.size,
    pages: cursors.size + 1,
    rejectsNonblankQueryCursorMismatch: true,
    milliseconds: {
      startup: Math.round(search - startup),
      search: Math.round(describe - search),
      describe: Math.round(ownership - describe),
      ownership: Math.round(performance.now() - ownership),
    },
    describedByKind: Object.fromEntries([...kinds].sort()),
    withExamples,
    byRegistryPlugin: Object.fromEntries([...counts].sort()),
    otherOwners: [...unknown].sort(),
    catalogIds,
    journeys,
  }, null, 2));
} finally {
  await client.close();
}
