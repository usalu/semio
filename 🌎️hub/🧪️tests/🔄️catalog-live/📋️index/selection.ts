import {orderCatalogNodes} from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/✅️catalog-verification/🗺️verification-plan/🟦️.ts";
import groups from "./🔣️.json" with {type:"json"};
import type { CompilerAdmissionControl } from "@semio-tech/process/compiler-capacity";
import { withRetainedLocalHubSourceV1, type LocalHubHostV1 } from "../../../🚀️local-bootstrap/🏃️execution/🟦️.ts";
import { trustedBootstrapCommittedClaimsV1, trustedBootstrapPreflightDescriptorsV1, trustedBootstrapPreflightSelectionV1, trustedBootstrapSelectPackages } from "../../../🏗️bootstrap/🧾️provenance/🧭️bootstrap-selection/🟦️.ts";

/** 🧩️ The authored union of owners whose five groups the mounted test must exercise. */
export function mountedAuthoredOwnerIdsV1(): readonly string[] {
  return [...new Set(Object.values(groups).flat())].sort();
}

/** 🔗️ Closes the authored owner set over verified descriptor dependencies and orders prerequisites first. */
export function resolveMountedSelectionV1(owners: readonly string[], dependencies: (id: string) => readonly string[]): readonly string[] {
  const pending = [...new Set(owners)], nodes = new Map<string, {pluginId:string;role:"plugin";dependsOn:readonly string[]}>();
  while (pending.length) {
    const id = pending.shift()!;
    if (nodes.has(id)) continue;
    if (nodes.size >= 256) throw Error("mounted catalog dependency closure exceeds its bound");
    const dependsOn = dependencies(id);
    nodes.set(id, {pluginId:id,role:"plugin",dependsOn});
    for (const dependency of dependsOn) if (!nodes.has(dependency)) pending.push(dependency);
  }
  return orderCatalogNodes([...nodes.values()]).map(node => node.pluginId);
}

/** 🛂️ Resolves and preflights the mounted group closure under the Host's retained sources. */
export function selectMountedTrustedCatalogV1(host: LocalHubHostV1, control: CompilerAdmissionControl) {
  return withRetainedLocalHubSourceV1(host, control, async source => {
    const ids = resolveMountedSelectionV1(mountedAuthoredOwnerIdsV1(), id =>
      trustedBootstrapCommittedClaimsV1(source.root, trustedBootstrapSelectPackages(id))[0]!.claims.directDependencies.map(dependency => dependency.pluginId));
    const selection = trustedBootstrapSelectPackages(ids.join(","));
    trustedBootstrapPreflightDescriptorsV1(source.root, selection);
    trustedBootstrapPreflightSelectionV1(source.root, selection);
    return selection;
  });
}
