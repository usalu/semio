import { join } from "node:path";
import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {parseGeneratedCatalogProjectionV1, resolveProjectedPluginIdsV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📖️catalog-view/🟦️.ts";
import {checkoutSnapshotBaseV1,checkoutSnapshotIdV1,readCheckoutSnapshotRowsV1,requireCheckoutSnapshotRootV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { readComponentSourceVerdictV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";

/** 🧩️ Resolves the canonical Generation3D app closure and its deployment directories. */
export function generation3dDeployment(projection) {
  const { entries, playgrounds } = projection;
  if (!playgrounds.some(row => row.variant === "generation3d")) throw Error("Generation3D playground declaration required");
  const ids = [...resolveProjectedPluginIdsV1("generation3d", entries, playgrounds)].sort();
  if (!ids.length) throw Error("Generation3D runtime closure is empty");
  const byId = new Map(entries.map(row => [row.pluginId, row]));
  return ids.map(id => byId.get(id));
}

/** 📚️ Reads the declared live or exact authenticated snapshot projection, with its byte identities. */
export async function generation3dCatalogEvidence(workspace,cut="live") {
 if(cut!=="live"&&!/^[a-f0-9]{64}$/u.test(cut))throw Error("Exact catalog cut required");
 const root=cut==="live"?workspace:join(checkoutSnapshotBaseV1(workspace),checkoutSnapshotIdV1(cut));
 if(cut!=="live"&&(await requireCheckoutSnapshotRootV1(root,workspace)).digest!==cut)throw Error("Catalog snapshot digest differs");
 const rows=cut==="live"?undefined:await readCheckoutSnapshotRowsV1(root),base="✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/",hashes={},data=[];
 for(const name of ["🔌️plugins.json","🎠️playgrounds.json"]){const path=base+name,bytes=readFileSync(join(root,path)),sha256=createHash("sha256").update(bytes).digest("hex");if(rows&&rows.get(path)!==sha256)throw Error("Catalog snapshot member differs: "+path);hashes[name]=sha256;data.push(JSON.parse(bytes.toString("utf8")));}
 if(cut!=="live"&&(await requireCheckoutSnapshotRootV1(root,workspace)).digest!==cut)throw Error("Catalog snapshot changed");
 return {sourceRoot:root,cut,hashes,projection:parseGeneratedCatalogProjectionV1({entries:data[0],playgrounds:data[1]})};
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
