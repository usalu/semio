/** 📦️ Publishes the declared Canvas runtime assets through the issued artifact staging port. */
import { stageAdmittedArtifactTreesV1, type ArtifactStageRequestV1 } from "../../../../🏃️process/📦️packages/🟦️typescript/📦️artifacts/📤️publication/🟦️.ts";
import { scriptCompilerAdmissionControlV1 } from "../../../../🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import type { ScriptInvocation } from "../../../../🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type { ResourceLeaseControl } from "../../../../🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import type { BuildMode } from "../../../../🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
import { runtimeAssetStageTrees } from "../🟦️.ts";

/** 🌳️ Carries the authored trees and the caller's exact invocation to the staging provider. */
export function canvasRuntimeAssetRequestV1(workspace: string, invocation: ScriptInvocation, phase: ResourceLeaseControl, mode: BuildMode, onPublished?: ArtifactStageRequestV1["onPublished"]): ArtifactStageRequestV1 {
  return { workspace, invocation, phase, mode, trees: productsRoot => runtimeAssetStageTrees(productsRoot, mode), ...(onPublished ? { onPublished } : {}) };
}

/** 🚚️ Stages every declared tree under the original operation's resource authority. */
export async function publishCanvasRuntimeAssetsV1(workspace: string, invocation: ScriptInvocation, mode: BuildMode, onPublished?: ArtifactStageRequestV1["onPublished"], control?:ResourceLeaseControl): Promise<void> {
  const phase = control ?? scriptCompilerAdmissionControlV1(invocation, "canvas:runtime-assets", 0);
  await stageAdmittedArtifactTreesV1(canvasRuntimeAssetRequestV1(workspace, invocation, phase, mode, onPublished));
}
