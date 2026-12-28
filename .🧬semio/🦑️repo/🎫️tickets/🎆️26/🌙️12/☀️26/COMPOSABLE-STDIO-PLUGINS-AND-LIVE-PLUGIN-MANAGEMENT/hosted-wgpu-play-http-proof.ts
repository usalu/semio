import assert from "node:assert/strict";
import Ajv2020 from "ajv/dist/2020";
import { trustedPluginModuleBundleSha256V1, trustedPluginModuleSourceOfEntryV1, verifyTrustedPluginModuleFileV1 } from "@semio-tech/framework/plugin-module";
import { decodeTrustedPluginModuleBundleV1, validateTrustedPluginModuleIndexV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🧬️schema/🟦️.ts";
import { SCOPED_TRUSTED_MODULE_PROXY_MOUNT_V1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/🛰️scoped-proxy/🟦️.ts";
import scopeSchema from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️server/🎫️issued-scope/🧬️schema/🔣️.json" with { type: "json" };

const options = new URLSearchParams(process.argv.slice(2).filter(arg => arg.startsWith("--")).map(arg => arg.slice(2)).join("&"));
const origin = new URL(options.get("origin") ?? "http://127.0.0.1:0");
const variant = options.get("variant") ?? "s";
const pluginId = options.get("plugin") ?? "stdio-text";
const expectedTags = options.getAll("tag");
if (!options.has("tag") && (pluginId === "stdio" || pluginId.startsWith("stdio-"))) expectedTags.push("stdio");
if (!options.has("tag") && pluginId === "stdio-office") expectedTags.push("spreadsheets");
assert.equal(origin.protocol, "http:");
assert.equal(origin.hostname, "127.0.0.1");
assert(origin.port && Number(origin.port) > 0 && origin.pathname === "/" && !origin.search && !origin.hash);
assert(!origin.username && !origin.password);
const signal = AbortSignal.timeout(60000);
const fetchPlay = (path: string) => fetch(new URL(path, origin), { signal, redirect: "error", cache: "no-store" });
const get = async (path: string) => {
  const response = await fetchPlay(path);
  assert.equal(response.status, 200, path);
  return response;
};

const policy = scopeSchema.$defs.Policy.const;
const page = await (await get("/?plugin=" + encodeURIComponent(variant))).text();
const marker = (page.match(/<meta\b[^>]*>/giu) ?? []).find(value => value.includes(policy.metaName) && value.includes(policy.metaValue));
assert(marker, "The launched page declares issued WGPU discovery");
const originMarker = (page.match(/<meta\b[^>]*>/giu) ?? []).find(value => value.includes(policy.originMetaName));
assert(originMarker, "The launched page declares the fixed issued Hub origin");
let issued = await fetchPlay(policy.endpoint);
while (issued.status === 503) {
  await issued.body?.cancel();
  signal.throwIfAborted();
  await Bun.sleep(250);
  issued = await fetchPlay(policy.endpoint);
}
assert.equal(issued.status, 200, policy.endpoint);
const scope = await issued.json();
assert(new Ajv2020({ strict: false }).validate(scopeSchema, scope));
assert(originMarker.includes(scope.hubOrigin));
assert.equal((await fetchPlay(policy.endpoint + "?selector=outside")).status, 404);
const allowed = new Set<string>(scope.pluginIds);
assert(allowed.has(pluginId), "The expected plugin belongs to the issued roster");

const index = validateTrustedPluginModuleIndexV1(await (await get(SCOPED_TRUSTED_MODULE_PROXY_MOUNT_V1)).json());
assert(index.modules.every(row => allowed.has(row.pluginId)));
const entry = index.modules.find(row => row.pluginId === pluginId);
assert(entry, "The running Hub lists the issued plugin");
for (const tag of expectedTags) assert(entry.tags?.includes(tag), "The scoped Play index retains " + tag + " for " + pluginId);
const bundlePath = SCOPED_TRUSTED_MODULE_PROXY_MOUNT_V1 + "/" + entry.bundleSha256;
const manifestBytes = new Uint8Array(await (await get(bundlePath)).arrayBuffer());
assert.equal(await trustedPluginModuleBundleSha256V1(manifestBytes), entry.bundleSha256);
const bundle = decodeTrustedPluginModuleBundleV1(manifestBytes, trustedPluginModuleSourceOfEntryV1(entry));
assert.equal(bundle.entry, entry.entry);
const asset = bundle.files.find(file => file.path === entry.entry);
assert(asset, "The expected entry is declared in the manifest");
const path = bundlePath + "/" + asset.path.split("/").map(encodeURIComponent).join("/");
const assetResponse = await get(path);
assert.equal(assetResponse.headers.get("content-length"), String(asset.byteLength));
assert(await verifyTrustedPluginModuleFileV1(asset, new Uint8Array(await assetResponse.arrayBuffer())));
assert.equal((await fetchPlay(bundlePath + "/outside.mjs")).status, 404);
console.log("PASS launched Play marker, issued plugin closure, live Hub module manifest and entry file");
