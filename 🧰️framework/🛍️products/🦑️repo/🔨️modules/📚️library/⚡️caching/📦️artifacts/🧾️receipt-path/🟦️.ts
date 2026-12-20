import {callerMachineWorkspaceV1} from "../📋️native-orchestration/📥️invocation/🟦️.ts";
import {realpathSync} from "node:fs";
import {isAbsolute,join,relative,resolve,sep} from "node:path";
import policy from "../../💾️storage/🔒️enforcement/📦️budget/🔣️policy.json" with {type:"json"};
import native from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🧬️schema/🔣️json/🟦️.ts";

/** 🪞️ Uses a declared checkout partition alias only when it resolves to the exact admitted machine artifact. */
export function artifactReceiptPathV1(workspace:string,directory:string,partition:"products"|"rust"):string{
 const root=resolve(workspace),physical=resolve(directory),inside=relative(root,physical);
 if(inside&&inside!==".."&&!inside.startsWith(".."+sep)&&!isAbsolute(inside))return physical;
 const mount=join(root,policy.partitions[partition].directory,native.definitions.ImageProtocol.const.mountDirectory);
 try{
  const suffix=relative(realpathSync(mount),physical);
  if(!suffix||suffix===".."||suffix.startsWith(".."+sep)||isAbsolute(suffix))return physical;
  const alias=join(mount,suffix);
  return realpathSync(alias)===realpathSync(physical)?alias:physical;
 }catch{return physical;}
}

/** 🧾️ Locates a receipt in the machine workspace issued to the snapshot caller. */
export function artifactReceiptLocationV1(caller:unknown,workspace:string,directory:string,partition:"products"|"rust"):Readonly<{workspace:string;path:string}>{
 const root=callerMachineWorkspaceV1(caller,workspace);return{workspace:root,path:artifactReceiptPathV1(root,directory,partition)};
}
