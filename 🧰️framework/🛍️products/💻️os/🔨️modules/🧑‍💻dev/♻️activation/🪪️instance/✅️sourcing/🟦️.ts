import {createHash} from "node:crypto";
import {join} from "node:path";
import {artifactFiles} from "../../../../🔌️plugin/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import {PREVIEW2_VENDOR_RELATIVE} from "../../../../🔌️plugin/🌐️browser-bundle/🕸️imports/🟦️.ts";
import {MODULE_SHARD_DIRECTORY} from "../../../../🔌️plugin/📇️registry/📦️deployment/🟦️.ts";
import {FONT_ASSET} from "../../../../../../../🔨️modules/🖼️canvas/🔤️fonts/🟦️.ts";
import {activationComponentDigestV1,activationFilesDigest} from "../../🔖️identity/🟦️.ts";
import {readActivationReceipt,type ActivationReceipt} from "../../🟦️.ts";
import type {ServeInstanceLayoutV1} from "../🟦️.ts";

/** ✅️ Verifies the exact Sourcing instance bytes and both distinct activation digest framings. */
export async function verifySourcingServeInstanceV1(layout:Pick<ServeInstanceLayoutV1,"variant"|"profile"|"modules"|"activation"|"extensions">,input:Readonly<{sourceModuleRoot:string;sourceExtensionsRoot:string;sourceReceipt:ActivationReceipt;directoryName:(pluginId:string)=>string;fontAsset:string;signal?:AbortSignal}>):Promise<void>{
 const ids=["sourcing","sourcing-module-beams","sourcing-module-slabs","sourcing-module-windows"],instance=readActivationReceipt(layout.activation),source=input.sourceReceipt,signal=input.signal;
 const exact=(receipt:ActivationReceipt)=>receipt.variant==="sourcing"&&receipt.profile==="prototype"&&receipt.plugins.length===ids.length&&new Set(receipt.plugins.map(row=>row.pluginId)).size===ids.length&&ids.every(id=>receipt.plugins.some(row=>row.pluginId===id));
 if(layout.variant!=="sourcing"||layout.profile!=="prototype"||!exact(source)||!exact(instance))throw Error("Exact Sourcing instance roster required");
 const support=new Map<string,string>();
 for(const directory of [PREVIEW2_VENDOR_RELATIVE,MODULE_SHARD_DIRECTORY]){
  signal?.throwIfAborted();const from=artifactFiles(join(input.sourceModuleRoot,directory)),to=artifactFiles(join(layout.modules,directory));if(!from.size||!to.size||await activationFilesDigest(from,signal)!==await activationFilesDigest(to,signal))throw Error("Sourcing instance support differs");for(const [name,path] of from)support.set(join(directory,name),path);
 }
 support.set(FONT_ASSET,input.fontAsset);const supportDigest=await activationFilesDigest(support,signal),sourceRows=new Map(source.plugins.map(row=>[row.pluginId,row])),instanceRows=new Map(instance.plugins.map(row=>[row.pluginId,row]));
 for(const id of ids){
  signal?.throwIfAborted();const prior=sourceRows.get(id)!,actual=instanceRows.get(id)!,name=input.directoryName(id),sourceDigest=await activationComponentDigestV1(join(input.sourceModuleRoot,name),signal),installedDigest=await activationComponentDigestV1(join(layout.modules,name),signal);
  if(createHash("sha256").update(supportDigest+sourceDigest).digest("hex")!==prior.artifactSha256||installedDigest!==sourceDigest||actual.artifactSha256!==sourceDigest||actual.sourceContentSha256!==prior.sourceContentSha256)throw Error("Sourcing instance component differs: "+id);
 }
 const original=artifactFiles(input.sourceExtensionsRoot),installed=artifactFiles(layout.extensions);if(!original.size||!installed.size||await activationFilesDigest(original,signal)!==await activationFilesDigest(installed,signal))throw Error("Sourcing instance extensions differ");
 signal?.throwIfAborted();
}
