import type {BuildGraphSelectionV1} from "../../../🕸️graph/🚪️admission/🟦️.ts";
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";

/** 🎯️ Requires a selected runtime project to have an original declared owner. */
export async function requireSelectedGraphQueryOwnersV1(root:string,args:readonly string[],selection:BuildGraphSelectionV1):Promise<void>{
 if(selection.kind==="owners"){const{readBuildOwnerRegistryV1}=await import("../../../🕸️graph/🚪️admission/🟦️.ts"),{selectBuildNamesV1}=await import("../../../🧭️selection/📥️options/🟦️.ts"),producer=await import("../../../🕸️graph/📥️inference/📍️coordinates/📖️physical/🟨️.mjs");if(!selectBuildNamesV1(readBuildOwnerRegistryV1(JSON.parse(producer.readBuildOwnerRegistrySourceV1(root))).owners,selection.projects,selection.exclude).length)throw refuseBuildV1("invalid","command.unknown-build-project",{args:String(args[2])});}
}
