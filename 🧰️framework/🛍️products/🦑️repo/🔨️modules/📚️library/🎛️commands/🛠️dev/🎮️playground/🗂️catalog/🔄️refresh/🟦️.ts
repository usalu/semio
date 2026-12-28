import { join } from "node:path";
import type { ScriptInvocation } from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { GENERATED_CATALOG_PROJECTION, GENERATED_PLAYGROUNDS_PROJECTION, GENERATED_PLUGINS_PROJECTION, runtimeCatalogProjectionRootV1 } from "../../../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/📖️catalog-view/🟦️.ts";
import { playgroundPhysicalKindV1, selectPlaygroundCatalogProviderV1 } from "../🏭️provider/🟦️.ts";

/** ✅️ Checks every required catalog output and the original source receipt. */
export async function playgroundCatalogCurrentV1(workspace:string,root:string):Promise<boolean>{
  const files=[GENERATED_CATALOG_PROJECTION,GENERATED_PLUGINS_PROJECTION,GENERATED_PLAYGROUNDS_PROJECTION,"📣️publication.json","🦀️catalog.json"];
  if(files.some(file=>playgroundPhysicalKindV1(join(root,file))!=="file"))return false;
  const [{catalogReceiptCurrentV1},{registryCatalogInputView},{TAXONOMY}]=await Promise.all([
    import("../../../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/🧾️catalog-receipt/🟦️.ts"),
    import("../../../../../📦️packages/🟦️typescript/📇️inventory/🟦️.ts"),
    import("../../../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/🔎️discovery/🟦️.ts"),
  ]);
  return catalogReceiptCurrentV1(workspace,root,registryCatalogInputView(workspace,TAXONOMY));
}

/** 🔄️ Refreshes the workspace-owned editor projection only when its input receipt is stale. */
export async function ensurePlaygroundCatalogV1(workspace: string, invocation: ScriptInvocation): Promise<string> {
  const owner=await selectPlaygroundCatalogProviderV1(workspace,runtimeCatalogProjectionRootV1());
  const root=join(workspace,owner.publication.outputRoot);
  if(!await playgroundCatalogCurrentV1(workspace,root)){
    const {GenerateScript}=await import("../../../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/📽️projection/🟦️.ts");
    await new GenerateScript(join(workspace,owner.projectRoot),workspace,invocation,owner.publication).run([]);
  }
  return root;
}
