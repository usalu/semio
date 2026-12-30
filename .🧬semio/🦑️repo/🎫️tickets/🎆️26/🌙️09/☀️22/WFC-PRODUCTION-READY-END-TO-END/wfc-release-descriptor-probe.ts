/** 📜️ Validates the deployed release descriptor pairs independently of the producer. */
import assert from "node:assert/strict";
import { relative, resolve } from "node:path";
import { pinnedChannelVersion } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔖️channel-version/🟦️.ts";
import { findPluginCargoFiles, parseCompiledComponentOwnerV1, parseComponentSourceOwnerV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🔎️discovery/🟦️.ts";
import { validateCatalogDescriptorPair } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/✅️catalog-verification/🧬️descriptor-pair/📁️filesystem/🟦️.ts";
import site from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🀄️wfc/🌐️site/🔣️.json" with { type: "json" };

const [folder = process.cwd(), ...owners] = process.argv.slice(2);
const workspace = resolve(folder);
const pin = pinnedChannelVersion(workspace);
const wanted = new Set(owners);
assert.equal(wanted.size, owners.length, "Duplicate component ID");
const verified = [];
const failures = [];
const found = new Set<string>();

for (const manifest of findPluginCargoFiles(workspace)) {
  const { pluginId } = parseComponentSourceOwnerV1(manifest, workspace);
  if (wanted.size && !wanted.has(pluginId)) continue;
  assert.ok(!found.has(pluginId), "Duplicate deployed component " + pluginId);
  found.add(pluginId);
  try {
    const pair = validateCatalogDescriptorPair(parseCompiledComponentOwnerV1(manifest, workspace), workspace);
    const descriptor = pair.descriptor as { executionProtocol?: { appChannelVersion?: number }; manifest?: { apps?: { id: string }[] } };
    assert.equal(descriptor.executionProtocol?.appChannelVersion, pin, pluginId + " app channel");
    const apps = descriptor.manifest?.apps?.map(app => app.id) ?? [];
    if (pluginId === "wfc") {
      for (const { variant } of site.editors) {
        for (const role of ["editor", "viewer"]) assert.ok(apps.includes("s.wfc." + variant + "@1/*#" + role), "Missing " + variant + " " + role);
      }
    }
    verified.push({ pluginId, descriptor: relative(workspace, pair.jsonPath), pack: relative(workspace, pair.packPath), sha256: pair.semanticSha256, apps: apps.length });
  } catch (error) {
    failures.push({ pluginId, diagnostic: String(error).slice(0, 400) });
  }
}
for (const id of wanted.size ? [...wanted] : ["wfc", "nest", "stdio-documents", "stdio-video"]) assert.ok(found.has(id), "Missing deployed component " + id);
assert.ok(found.size, "No deployed components discovered");
console.log(JSON.stringify({ pin, discovered: found.size, verifiedCount: verified.length, failureCount: failures.length, failures: failures.slice(0, 12), wfc: verified.find(row => row.pluginId === "wfc"), verified: failures.length ? [] : verified }));
if (failures.length) process.exitCode = 1;
