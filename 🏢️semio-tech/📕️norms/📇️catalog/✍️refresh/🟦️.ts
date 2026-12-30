import { join } from "node:path";
import { readFileSync } from "node:fs";
import { requireNormsRefreshDeclaredInputsV1 } from "./🔏️inputs/🟦️.ts";
import { normsComponentManifestPathsV1 } from "../📸️source/🟦️.ts";
import { normsRefreshSelectionV1 } from "./📋️plan.ts";
import { parseComponentSourceOwnerV1 } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🔎️discovery/🟦️.ts";
import { describeComponentsV1 } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts";
import { readNativeCallerAuthorityV1, sameCallerCheckoutV1 } from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
import { withRepositoryCompilerRuntimeEntriesV1 } from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🟦️.ts";
import { repositoryCargoNetworkV1 } from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📥️dependencies/🟦️.ts";
import { requireIssuedResourceControlInvocationV1, type ScriptInvocation } from "../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type { ResourceLeaseControl } from "../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";

/** ✍️ Refreshes only the authored Norms component descriptors through the ordinary release model driver. */
export async function refreshNormsReleaseDescriptorsV1(workspace: string, invocation: ScriptInvocation, control: ResourceLeaseControl): Promise<void> {
  requireIssuedResourceControlInvocationV1(control, invocation);
  const authority = readNativeCallerAuthorityV1(invocation.capabilities);
  if (authority.original.buildMode !== "release" || !sameCallerCheckoutV1(authority.original, workspace) || authority.sourceRoot !== workspace) throw Error("A live Norms release Original is required");
  const manifests = normsComponentManifestPathsV1();
  const project = JSON.parse(readFileSync(join(workspace, "🏢️semio-tech/📕️norms/📋️project.json"), "utf8"));
  requireNormsRefreshDeclaredInputsV1(project.targets?.["refresh-release-descriptors"], manifests);
  const owners = manifests.map(path => {
    const manifest = join(workspace, path), owner = parseComponentSourceOwnerV1(manifest, workspace);
    return { pluginId: owner.pluginId, name: owner.packageName, manifest };
  });
  const selection = normsRefreshSelectionV1(owners);
  await withRepositoryCompilerRuntimeEntriesV1(authority.codeRoot, invocation, control, () => describeComponentsV1(workspace, invocation, selection.segments, control, repositoryCargoNetworkV1(invocation, workspace), plan => selection.requirePlan(plan.passes.flatMap(pass => pass.packages)), selection.requireOutcome));
}
