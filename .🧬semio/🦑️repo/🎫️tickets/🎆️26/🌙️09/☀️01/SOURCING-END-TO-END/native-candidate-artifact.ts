import { strict as assert } from "node:assert";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import anchors from "./native-candidate-source-anchors.json";

const workspace = process.cwd();
const dev = join(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev");
const activation = join(dev, "♻️activation");
const plugin = join(dev, "../🔌️plugin");
const ids = ["sourcing", "sourcing-module-beams", "sourcing-module-slabs", "sourcing-module-windows"];

/** 🧬️ Verifies the actual live Sourcing lease, activated modules and the four native source revisions. */
export async function nativeCandidateProof(origin: string) {
  const policy = JSON.parse(await readFile(join(workspace, "✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🔣️.json"), "utf8"));
  process.env.SEMIO_PLUGIN_CATALOG ??= join(workspace, policy.outputRoot);
  const { listServeInstancesV1, readServeInstanceLeaseV1, serveInstanceLayoutV1 } = await import(join(activation, "🪪️instance/🟦️.ts"));
  const { readActivationReceipt } = await import(join(activation, "🟦️.ts"));
  const { activationComponentDigestV1 } = await import(join(activation, "🔖️identity/🟦️.ts"));
  const { moduleDirectoryName } = await import(join(plugin, "📇️registry/📦️deployment/🟦️.ts"));
  const { runtimeCatalogBuildInventoryV1 } = await import(join(plugin, "📇️registry/📖️catalog-view/🟦️.ts"));
  const leases = listServeInstancesV1(workspace, "prototype").filter((row: { origin: string; variant: string; state: string }) =>
    row.origin === new URL(origin).origin && row.variant === "sourcing" && row.state === "serving");
  assert.equal(leases.length, 1, "Expected one live managed Sourcing activation");
  const lease = leases[0];
  const layout = serveInstanceLayoutV1(workspace, lease.owner, "sourcing", "prototype");
  const receipt = readActivationReceipt(layout.activation);
  assert.equal(receipt.variant, "sourcing");
  assert.equal(receipt.profile, "prototype");
  const rows = [...receipt.plugins].sort((a, b) => a.pluginId.localeCompare(b.pluginId));
  assert.deepEqual(rows.map(row => row.pluginId), ids);
  const directories = runtimeCatalogBuildInventoryV1().moduleDirectories;
  const modules = [];
  for (const row of rows) {
    const directory = join(layout.modules, moduleDirectoryName(row.pluginId, directories));
    const artifactSha256 = await activationComponentDigestV1(directory, AbortSignal.timeout(60_000));
    assert.equal(artifactSha256, row.artifactSha256, row.pluginId);
    modules.push({ pluginId: row.pluginId, artifactSha256 });
    const manifest = JSON.parse(await readFile(join(directory, "🧾️sources.json"), "utf8"));
    for (const [file, digest] of Object.entries(anchors)) {
      const matching = manifest.rows.filter((entry: [string, string]) => entry[0] === file);
      assert.equal(matching.length, 1, file);
      assert.equal(matching[0][1], digest, file);
    }
  }
  assert.deepEqual(readServeInstanceLeaseV1(layout), lease);
  assert.deepEqual(readActivationReceipt(layout.activation), receipt);
  return { origin, owner: lease.owner, pid: lease.pid, startedAtMs: lease.startedAtMs, modules, anchors };
}

if (import.meta.main) {
  assert.equal(process.argv[2], "http://127.0.0.1:6082/");
  console.log(JSON.stringify(await nativeCandidateProof(process.argv[2])));
}
