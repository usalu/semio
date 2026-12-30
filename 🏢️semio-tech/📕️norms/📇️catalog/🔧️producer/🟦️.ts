import { join, posix } from "node:path";
import { pinnedChannelVersion, staleChannelDescribeOutputsV1 } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔖️channel-version/🟦️.ts";
import { parseComponentSourceOwnerV1 } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🔎️discovery/🟦️.ts";
import { REGISTRY_DESCRIPTOR_MAX_BYTES } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🧬️schema/🟦️.ts";
import { buildComponentClosureV1, captureComponentRunSourceV1 } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts";
import { componentSnapshotPlanV1 } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🟦️.ts";
import { withPreparedRetainedComponentClaimV1 } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🔏️retained/🟦️.ts";
import { SupportScript } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🚀️commands/🟦️.ts";
import { withPrivateReleaseDescriptorEmitterV1 } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/🟦️.ts";
import { issueDescriptorEmitterReleaseRequestV1 } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/🤝️release-handoff/🟦️.ts";
import { readArtifactBytesV1 } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import { readNativeCallerAuthorityV1, sameCallerCheckoutV1 } from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
import { withRetainedRepositoryCompilerStoreV1 } from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts";
import { repositoryCargoNetworkV1 } from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📥️dependencies/🟦️.ts";
import type { ResourceLeaseControl } from "../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import { requireIssuedResourceControlInvocationV1, scriptInvocationEnvironment, withScriptInvocationCapacityReadyV1, type ScriptInvocation } from "../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { NORMS_RELEASE_LICENSE_PATH, normsComponentManifestPathsV1, withNormsReleaseSourceV1 } from "../📸️source/🟦️.ts";
import { requireNormsReleasePlanV1 } from "./📋️plan.ts";

/** 🧾️ Refuses a known-stale committed channel before reserving native compilation. */
async function requireCurrentNormsDescriptorsV1(root: string, owners: readonly Readonly<{ cratePath: string }>[], signal: AbortSignal): Promise<void> {
  const pin = pinnedChannelVersion(root), text = new TextDecoder("utf-8", { fatal: true }), stale: string[] = [];
  for (const owner of owners) {
    const path = posix.join(owner.cratePath, "../..", "🔣️.json");
    const bytes = await readArtifactBytesV1(join(root, path), REGISTRY_DESCRIPTOR_MAX_BYTES, signal);
    stale.push(...staleChannelDescribeOutputsV1([{ path, text: text.decode(bytes) }], pin));
  }
  if (stale.length) throw Error(`The committed Norms descriptors need release describe for app channel ${pin}:\n${stale.join("\n")}`);
}

/** 🏗️ Builds per-cut browser modules through the retained Cargo and descriptor publisher. */
export async function buildNormsReleaseComponentsV1(workspace: string, invocation: ScriptInvocation, control: ResourceLeaseControl, sourceDigest?: string): Promise<string> {
  requireIssuedResourceControlInvocationV1(control, invocation);
  const { original } = readNativeCallerAuthorityV1(invocation.capabilities);
  if (original.buildMode !== "release" || !sameCallerCheckoutV1(original, workspace)) throw Error("A release invocation in the Norms workspace is required");
  const environment = scriptInvocationEnvironment(invocation, process.env);
  let digest = sourceDigest;
  if (digest === undefined) {
    const live = normsComponentManifestPathsV1().map(manifest => parseComponentSourceOwnerV1(join(workspace, manifest), workspace));
    await requireCurrentNormsDescriptorsV1(workspace, live, control.signal);
    await withScriptInvocationCapacityReadyV1(invocation, async () => {}, control.signal);
    digest = (await captureComponentRunSourceV1(workspace, { invocation, control, pluginIds: new Set(live.map(owner => owner.pluginId)), additionalSnapshotRoots: ["🏢️semio-tech", NORMS_RELEASE_LICENSE_PATH] })).digest;
  }
  await withNormsReleaseSourceV1(workspace, digest, control.signal, async source => {
    await requireCurrentNormsDescriptorsV1(source.root, source.components, control.signal);
    await withScriptInvocationCapacityReadyV1(invocation, async () => {}, control.signal);
    const pluginIds = new Set(source.components.map(owner => owner.pluginId));
    const owners = source.components.map(owner => ({ name: owner.packageName, manifest: join(workspace, owner.cratePath, "Cargo.toml") }));
    const plan = componentSnapshotPlanV1(workspace, source.root, pluginIds, "release");
    requireNormsReleasePlanV1(owners, plan.passes.flatMap(pass => pass.packages));
    await withPreparedRetainedComponentClaimV1(workspace, invocation, { sourceRoot: source.root, sourceDigest: source.digest }, pluginIds, async (claim, phase) => {
      const support = join(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️packages/🟦️typescript");
      await new SupportScript(support, workspace, invocation).runWithRetainedComponentClaimV1([], claim, phase);
      const outcome = await withRetainedRepositoryCompilerStoreV1(workspace, "release", phase, environment, compiler =>
        withPrivateReleaseDescriptorEmitterV1(workspace, invocation, compiler, source.root, issueDescriptorEmitterReleaseRequestV1(invocation), (tool, emitter) =>
          buildComponentClosureV1(workspace, pluginIds, { invocation, retainedClaim: claim, retainedEmitter: emitter, facet: "browser", network: repositoryCargoNetworkV1(invocation, workspace), control: tool.control, serialCompilerGrowth: true })));
      if (outcome.failed.length || outcome.staged.length !== owners.length) throw Error(`The Norms component release is incomplete. See ${outcome.report}`);
    });
  });
  return digest;
}
