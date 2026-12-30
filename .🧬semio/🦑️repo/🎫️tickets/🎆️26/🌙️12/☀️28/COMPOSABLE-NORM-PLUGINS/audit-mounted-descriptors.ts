import { join } from "node:path";

const root = process.cwd();
const { mountedAuthoredOwnerIdsV1, mountedNormGroupTags, preflightMountedRuntimeChannelV1 } = await import(join(root, "🌎️hub/🧪️tests/🔄️catalog-live/📋️index/selection.ts"));
const { trustedBootstrapCommittedClaimsV1, trustedBootstrapSelectPackages } = await import(join(root, "🌎️hub/🏗️bootstrap/🧾️provenance/🧭️bootstrap-selection/🟦️.ts"));
const tags = [...mountedNormGroupTags, "stdio", "spreadsheets", "video", "semio-artifacts", "3d-artifacts"];
const groups = Object.fromEntries(tags.map(tag => [tag, mountedAuthoredOwnerIdsV1([tag])]));
preflightMountedRuntimeChannelV1(root);
const results = new Map<string, { pluginId: string; dependencies: string[] } | { pluginId: string; refusal: string }>();
const pending = new Set<string>(Object.values(groups).flat());
for (const pluginId of pending) {
  if (results.size >= 256) throw Error("Mounted catalog audit exceeds its bound");
  try {
    const [row] = trustedBootstrapCommittedClaimsV1(root, trustedBootstrapSelectPackages(pluginId));
    const dependencies = row.claims.directDependencies.map(dependency => dependency.pluginId);
    results.set(pluginId, { pluginId, dependencies });
    for (const id of dependencies) pending.add(id);
  } catch (error) {
    results.set(pluginId, { pluginId, refusal: error instanceof Error ? error.message : String(error) });
  }
}
console.log(JSON.stringify({ groups, owners: [...results.values()].sort((a, b) => a.pluginId.localeCompare(b.pluginId)) }, null, 2));
