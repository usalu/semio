import { lstat } from "node:fs/promises";
import { basename, join } from "node:path";
import { buildAdmittedCargoArtifactsV1 } from "@semio-tech/process/cargo-test";
import { withCapturedCargoArtifactsTaskV1 } from "@semio-tech/process/native-build";
import { decodeCargoProvenanceV1 } from "@semio-tech/process/native-receipt";
import { scriptInvocationEnvironment, type ScriptInvocation } from "@semio-tech/process/routing";
import type { CompilerAdmissionControl } from "@semio-tech/process/compiler-capacity";
import { readNativeCallerAuthorityV1 } from "@semio-tech/repo-lib/artifacts";
import { checkoutSnapshotPathV1, holdCheckoutSnapshotV1, requireCheckoutSnapshotRootV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { mcpGeneratedPrerequisiteRequestsV1, MCP_MANIFEST_REL } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🏗️staging/🟦️.ts";
import mcpSchema from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🏗️staging/🧬️schema/🔣️.json" with { type: "json" };

type ExecutableBinding = Readonly<{ digest: string; bytes: number; permissions: number }>;

/** 🧷️ Compares a retained publication with the actual completed compiler output. */
export function matchesSnapshotExecutable(observed: ExecutableBinding, published: ExecutableBinding): boolean {
  return published.digest === observed.digest && published.bytes === observed.bytes && published.permissions === observed.permissions;
}

/** 🪪️ Publishes the MCP binary under its managed snapshot manifest and retains the actual compiler binding. */
export async function buildSnapshotMcpArtifact(
  repoRoot: string, sourceRoot: string, invocation: ScriptInvocation, control: CompilerAdmissionControl, name: string,
): Promise<{ manifest: string; binding: ExecutableBinding }> {
  const authority = readNativeCallerAuthorityV1(invocation.capabilities);
  if (authority.repositoryRoot !== repoRoot || authority.original.buildMode !== "release") throw new Error("Original release MCP source authority required");
  await requireCheckoutSnapshotRootV1(sourceRoot, repoRoot);
  await holdCheckoutSnapshotV1(repoRoot, basename(sourceRoot));
  if (mcpGeneratedPrerequisiteRequestsV1(sourceRoot).length) throw new Error("Managed MCP snapshot is missing generated input");
  const manifest = checkoutSnapshotPathV1({ root: sourceRoot, origin: repoRoot }, join(repoRoot, MCP_MANIFEST_REL));
  const spec = mcpSchema.definitions.Producer.const;
  let binding: ExecutableBinding | undefined;
  await buildAdmittedCargoArtifactsV1(manifest, ["--package", spec.package, "--bin", spec.binary], repoRoot, {
    sourceRoot, producer: "artifact", invocation, control, sourcesRecord: spec.sourcesRecord,
    environment: scriptInvocationEnvironment(invocation, process.env),
    consume: capture => withCapturedCargoArtifactsTaskV1(capture, async view => {
      const file = view.files.get(name);
      const observation = decodeCargoProvenanceV1(view.observation);
      const outputs = observation.units.flatMap(unit => unit.artifacts).filter(row => row.stagedPath?.replaceAll("\\", "/").split("/").at(-1) === name);
      const output = outputs[0];
      if (!file || view.owner !== MCP_MANIFEST_REL || observation.status !== 0 || observation.cancelled || outputs.length !== 1 || !output?.sha256 || output.sha256 !== output.stagedSha256)
        throw new Error("Actual completed snapshot MCP executable required");
      const facts = await lstat(file);
      if (!facts.isFile() || facts.isSymbolicLink() || facts.nlink !== 1 || facts.size < 1) throw new Error("Physical snapshot MCP executable required");
      await view.recheck();
      binding = { digest: output.sha256, bytes: facts.size, permissions: facts.mode & 0o777 };
    }),
  });
  if (!binding) throw new Error("Completed snapshot MCP binding required");
  return { manifest, binding };
}
