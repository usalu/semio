import { stageAdmittedArtifactTreesV1 } from "../../../../🏃️process/📦️packages/🟦️typescript/📦️artifacts/📤️publication/🟦️.ts";
import { scriptCompilerAdmissionControlV1 } from "../../../../🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import type { ScriptInvocation } from "../../../../🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { runtimeAssetStageTrees } from "../🟦️.ts";

/** 📦️ Publishes the declared Canvas asset trees under the admitted build and storage custody. */
export async function publishCanvasRuntimeAssetsV1(workspace: string, invocation: ScriptInvocation, mode: "prototype" | "release"): Promise<void> {
  const phase = scriptCompilerAdmissionControlV1(invocation, "canvas:runtime-assets", 60000);
  await stageAdmittedArtifactTreesV1({ workspace, invocation, phase, mode, trees: productsRoot => runtimeAssetStageTrees(productsRoot, mode) });
}
