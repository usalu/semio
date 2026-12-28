import assert from "node:assert/strict";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { brotliCompressSync, constants, gzipSync } from "node:zlib";
import { decodePackValue, encodePackValue } from "@semio-tech/framework/packs";

const [root, scopeOwner] = process.argv.slice(2);
assert.ok(root && scopeOwner);
const { scopeContributionsJson } = await import(pathToFileURL(scopeOwner).href);
const candidates = ["🔌️plugin-modules", "🧩️extension-modules"].flatMap(category =>
  readdirSync(join(root, category)).sort().map(directory => join(root, category, directory, "🛂️.descriptor.semio")),
).filter(existsSync);
const catalogs = candidates.map(file => {
  const descriptor = decodePackValue(readFileSync(file));
  assert.ok(descriptor && typeof descriptor === "object" && "manifest" in descriptor);
  const manifest = descriptor.manifest as { pluginId: string; topicContributions: Array<{ topic: string; payloadJson?: string }>; apps?: Array<{ id: string; commands?: Array<{ id: string; params?: unknown; parameters?: unknown }> }> };
  assert.ok(manifest.pluginId);
  return { pluginId: manifest.pluginId, manifest };
});
const receiver = catalogs.find(row => row.pluginId === "process");
assert.ok(receiver);
assert.deepEqual(catalogs.flatMap(row => row.manifest.topicContributions.map(entry => entry.topic)).filter(topic => topic !== "process.machines"), []);
const encoder = new TextEncoder();
const json = scopeContributionsJson(catalogs, receiver.pluginId, ["process.machines"]);
const entries = JSON.parse(json) as Array<{ pluginId: string; topicContribution: unknown }>;
function measureExtent(value: unknown, depth = 0): { items: number; depth: number } {
  if (value === null || typeof value !== "object") return { items: 1, depth };
  const containerDepth = depth + 1;
  const object = value as Record<string, unknown>;
  const children = Array.isArray(value) ? value : Object.values(object);
  let items = 1 + (Array.isArray(value) ? 0 : Object.keys(object).length);
  let maximum = containerDepth;
  for (const child of children) { const result = measureExtent(child, containerDepth); items += result.items; maximum = Math.max(maximum, result.depth); }
  return { items, depth: maximum };
}
const extent = measureExtent(entries);
const fields = ["appId", "moduleId", "label", "iconId", "machinesJson"];
const selected = entries.filter(entry => {
  const contribution = entry.topicContribution as { topic?: string; payload?: Record<string, unknown> } | null;
  const payload = contribution?.payload;
  return contribution?.topic === "process.machines" && payload?.appId === "process3d-play" && fields.every(field => typeof payload[field] === "string" || (field === "label" && payload[field] !== null && typeof payload[field] === "object"));
});
const details = selected.map(entry => {const payload=(entry.topicContribution as {payload:Record<string,unknown>}).payload;return {pluginId:entry.pluginId,moduleId:payload.moduleId,machinesBytes:encoder.encode(payload.machinesJson as string).length};});
const excluded = entries.filter(entry=>!selected.includes(entry));
const excludedShapes:Record<string,number>={};
for(const entry of excluded){const payload=(entry.topicContribution as {payload?:Record<string,unknown>}|null)?.payload;const shape=payload?Object.keys(payload).sort().join(","):"missing";excludedShapes[shape]=(excludedShapes[shape]??0)+1;}
for (const entry of selected) {
  const contribution=entry.topicContribution as {payload:Record<string,unknown>};
  const payload=contribution.payload;
  assert.ok(Object.keys(payload).length<=63);
  for (const [key,value] of Object.entries(payload)) {
    if (key==="label" && value!==null && typeof value==="object") {
      const labels=Object.entries(value);
      assert.ok(labels.length>0&&labels.length<=16);
      for(const [language,text] of labels) assert.ok(language.length>0&&encoder.encode(language).length<=35&&typeof text==="string"&&encoder.encode(text).length<=500*1024-64);
    } else assert.ok(typeof value==="string"&&encoder.encode(value).length<=500*1024-64);
  }
}
const units = selected.map(entry => encoder.encode(JSON.stringify([entry])).length);
const extentReport = { ...extent, selected: selected.length, unitPlugins: selected.map(entry=>entry.pluginId), details, excludedShapes, unitBytes: units, totalUnitBytes: units.reduce((a,b)=>a+b,0), serializedInputBytes: encoder.encode(JSON.stringify(entries)).length };
assert.equal(entries.length, 91);
assert.equal(selected.length, 5);
assert.ok(extent.depth <= 32 && extent.items <= 65536 && extentReport.serializedInputBytes <= 8 * 1024 * 1024);
assert.ok(units.every(bytes => bytes <= 500 * 1024 - 64));
assert.ok(units.length <= 128 && extentReport.totalUnitBytes <= 2 * 1024 * 1024 - 128 * 64);
console.log(JSON.stringify({ structuredExtent: extentReport }));
const canonical = encoder.encode(json);
const largest = entries.map(entry => ({ pluginId: entry.pluginId, bytes: encoder.encode(JSON.stringify(entry)).length })).sort((a, b) => b.bytes - a.bytes);
const editor = receiver.manifest.apps?.find(app => app.commands?.some(command => command.id === "setContributions"));
assert.ok(editor);
const invocation = { address: { owner: { app: { pluginId: receiver.pluginId, appId: editor.id } }, commandId: "setContributions" }, arguments: { json, page: 0, pageCount: 1 } };
const invoked = encoder.encode(JSON.stringify(invocation));
const gzip = gzipSync(canonical);
const brotli = brotliCompressSync(canonical, { params: { [constants.BROTLI_PARAM_QUALITY]: 6 } });
console.log(JSON.stringify({ editor: editor.id, descriptors: catalogs.length, stock: catalogs.map(({ pluginId, manifest }) => ({ pluginId, entries: manifest.topicContributions.length })), entries: entries.length, jsonBytes: canonical.length, invocationJsonBytes: invoked.length, invocationPackBytes: encodePackValue(invocation).length, gzipBytes: gzip.length, brotliBytes: brotli.length, largest: largest.slice(0,4) }));
