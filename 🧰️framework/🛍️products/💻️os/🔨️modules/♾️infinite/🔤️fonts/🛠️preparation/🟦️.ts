import {lstatSync} from "node:fs";
import type {ArtifactPublicationOptions} from "../../../../../../🔨️modules/🏃️process/📦️artifacts/📤️publication/🟦️.ts";
import {join} from "node:path";
import {readNativeCallerAuthorityV1,sameCallerCheckoutV1} from "@semio-tech/repo-lib/artifacts";
import type {ScriptInvocation} from "@semio-tech/process/routing";
import {FONT_ASSET} from "../../../../../../🔨️modules/🖼️canvas/🔤️fonts/🟦️.ts";
import {fontAssetPublicationRootV1} from "../../../../../../🔨️modules/🖼️canvas/🔤️fonts/📦️publication/🟦️.ts";
import {publishedCargoArtifactDirectoryV1} from "../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📤️published/🟦️.ts";
import {repositoryCachePartitionRootDataV1} from "../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const toolOwner="🧰️framework/🔨️modules/🖼️canvas/🔤️fonts/📦️packages/🦀️rust",policy=schema.definitions.Protocol.const;
function missing(root:string,files:readonly string[]):boolean{
 let absent=false;for(const file of files){try{if(!lstatSync(join(root,file)).isFile())throw Error("Expected physical font publication file");}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT"){absent=true;continue;}throw error;}}return absent;
}

/** 🧭️ Orders the actual packer and font publication prerequisites. */
export function fontPreparationActionsV1(fontMissing:boolean,packerMissing:boolean):readonly string[]{
 if(typeof fontMissing!=="boolean"||typeof packerMissing!=="boolean")throw Error("Exact font preparation state required");
 return Object.freeze(fontMissing?packerMissing?[policy.build,policy.publish]:[policy.publish]:[]);
}

/** 🔤️ Ensures the selected mode's managed font product using the existing native owners. */
export async function ensureInfiniteFontPublicationV1(workspace:string,invocation:ScriptInvocation,mode:"prototype"|"release",onPublished?:ArtifactPublicationOptions["onPublished"]):Promise<void>{
 const authority=readNativeCallerAuthorityV1(invocation.capabilities);if(!sameCallerCheckoutV1(authority.original,workspace)||authority.original.buildMode!==mode)throw Error("Exact Original font preparation required");
 const products=repositoryCachePartitionRootDataV1(workspace,"products"),fontMissing=missing(fontAssetPublicationRootV1(products,mode),[".semio-artifact.json",FONT_ASSET]);if(!fontMissing&&!onPublished)return;
 const tool=join(workspace,toolOwner),compiler=repositoryCachePartitionRootDataV1(workspace,"rust"),packerMissing=missing(publishedCargoArtifactDirectoryV1(compiler,join(tool,"Cargo.toml"),mode),[".semio-artifact.json"]);
 for(const action of fontPreparationActionsV1(fontMissing||!!onPublished,packerMissing)){
  if(action===policy.build){const {FontAssetToolBuildScript}=await import("../../../../../../🔨️modules/🖼️canvas/🔤️fonts/📦️packages/🦀️rust/📜️script.ts");await new FontAssetToolBuildScript(tool,workspace,invocation).run([]);}
  else if(action===policy.publish){const {FontsScript,ROOT}=await import("../../🧪️tests/🔬️rust-package-commands/🟦️.ts");await new FontsScript(ROOT,workspace,invocation).run([],onPublished);}
 }
}
