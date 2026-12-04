import { join } from "node:path";
import { readRequiredCatalogProjectionV1, resolveProjectedPluginIdsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📖️catalog-view/🟦️.ts";
import { readComponentSourceVerdictV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";

/** 🧩️ Resolves the canonical Generation3D app closure and its deployment directories. */
export function generation3dDeployment(projection = readRequiredCatalogProjectionV1()) {
  const { entries, playgrounds } = projection;
  if (!playgrounds.some(row => row.variant === "generation3d")) throw Error("Generation3D playground declaration required");
  const ids = [...resolveProjectedPluginIdsV1("generation3d", entries, playgrounds)].sort();
  if (!ids.length) throw Error("Generation3D runtime closure is empty");
  const byId = new Map(entries.map(row => [row.pluginId, row]));
  return ids.map(id => byId.get(id));
}

/** 🔏️ Requires activation and current canonical source witnesses for the whole closure. */
export function verifyGeneration3dSourceCoverage(workspace, modules, activated, projection) {
  const deployment = generation3dDeployment(projection);
  const owners = new Set(activated.map(row => row.pluginId));
  const missing = deployment.filter(row => !owners.has(row.pluginId)).map(row => row.pluginId);
  if (missing.length) throw Error("Missing activated components: " + missing.join(", "));
  for (const { pluginId, directoryName } of deployment) {
    const verdict = readComponentSourceVerdictV1(join(modules, directoryName), workspace);
    if (verdict.kind === "current") continue;
    const detail = verdict.kind === "stale" ? verdict.changed[0].path : verdict.reason;
    throw Error(`${pluginId}: current component source proof required (${detail})`);
  }
  return deployment;
}
