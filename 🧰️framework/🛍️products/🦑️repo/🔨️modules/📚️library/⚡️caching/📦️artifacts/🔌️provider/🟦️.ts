import { join } from "node:path";
import type { ArtifactStagingProviderV1, ArtifactStageRequestV1, ArtifactStageTreeV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/📤️publication/🟦️.ts";
import { withRepositoryCacheStoreV1 } from "../../💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts";
import { readNativeCallerAuthorityV1 } from "../📋️native-orchestration/📥️invocation/🟦️.ts";
import { stageRepositoryArtifacts, withRepositoryArtifactDestinationV1 } from "../🟦️.ts";

/** 🌳️ Forwards each independent live publication before starting the next tree. */
export async function stageTreePublicationsV1(trees:readonly ArtifactStageTreeV1[],stage:(tree:ArtifactStageTreeV1,onPublished:ArtifactStageRequestV1["onPublished"])=>Promise<void>,onPublished?:ArtifactStageRequestV1["onPublished"]):Promise<void>{
  for(const tree of trees)if(tree.files.length)await stage(tree,onPublished);
}

/** 🔌️ Implements the framework artifact staging port with the repository product store and its provenance-marked destinations. */
export const provider: ArtifactStagingProviderV1 = {
  async stageTrees({ workspace, invocation, phase, mode, trees, onPublished }) {
    if (mode !== readNativeCallerAuthorityV1(invocation.capabilities).original.buildMode) throw Error("Original build mode required");
    await withRepositoryCacheStoreV1(workspace, "products", invocation, phase, async store => {
      await stageTreePublicationsV1(trees(store.root), async (tree, callback) => {
        await withRepositoryArtifactDestinationV1({ workspace, invocation, storage: store.storage, control: store.control, phaseControl: phase, directory: tree.root }, destination => stageRepositoryArtifacts(destination, tree.owner, new Map(tree.files.map(({ name, source }) => [name, join(workspace, source)])), callback ? { onPublished: callback } : undefined));
      }, onPublished);
    });
  },
};
