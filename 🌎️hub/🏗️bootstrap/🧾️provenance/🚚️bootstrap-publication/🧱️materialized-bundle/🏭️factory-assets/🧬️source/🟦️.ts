import {isDeepStrictEqual} from "node:util";
import {join,relative,sep} from "node:path";
import {readPhysicalFileV1,type FileObservationControlV1} from "@semio-tech/framework-filesystem/observation";
import {readCheckoutSnapshotRowsV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {readReleaseFactoryShardRosterV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🔎️discovery/🧩️factory-shards/🟦️.ts";
import {componentStageTargetV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🧩️component-stage/🟦️.ts";
import {DESCRIPTOR_PACK_FILENAME} from "@semio-tech/framework-plugin/describe/component-build";
import type {RetainedFactoryModelsViewV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/👓️reading/🏭️factory/🟦️.ts";
import {trustedCatalogByteClaimV1} from "../../../../🟦️.ts";

/** 📖️ Reads codec authority and merged descriptor bytes using the held factory model cut ledger. */
export async function readTrustedFactorySourceV1(view:RetainedFactoryModelsViewV1,control:FileObservationControlV1){
 const {sourceRoot}=view.source,manifest=join(sourceRoot,...view.roster.owner.manifest.split("/")),target=componentStageTargetV1(sourceRoot,manifest);
 if(target.pluginId!==view.roster.plugin||target.packageName!==view.roster.owner.name)throw Error("Exact source-authored release factory root required");
 const ledger=await readCheckoutSnapshotRowsV1(sourceRoot);
 const read=async(path:string,maximum:number)=>{
  const relativePath=relative(sourceRoot,path).split(sep).join("/");
  const observed=await trustedCatalogByteClaimV1(sourceRoot,path,{...control,maxBytes:Math.min(control.maxBytes,maximum)});
  const captured=await readPhysicalFileV1(path,{...control,maxBytes:Math.min(control.maxBytes,maximum)});
  if(observed.relativePath!==relativePath||captured.claim.sha256!==observed.sha256||captured.claim.sha256!==ledger.get(relativePath)){
   captured.bytes.fill(0);throw Error("Source-authority bytes differ from held release cut");
  }
  return captured;
 };
 const authored=await read(manifest,65536);
 try{
  const codec=readReleaseFactoryShardRosterV1(Bun.TOML.parse(new TextDecoder("utf-8",{fatal:true}).decode(authored.bytes)));
  if(!codec||!isDeepStrictEqual(codec.shards,view.roster.shards))throw Error("Exact source-authored release codec owner required");
  const descriptor=await read(join(target.ownerRoot,DESCRIPTOR_PACK_FILENAME),4194304);
  return Object.freeze({codecOwner:codec.codecOwner,...(codec.creationTarget?{creationTarget:codec.creationTarget}:{}),packageId:target.packageId,descriptor});
 }finally{authored.bytes.fill(0);}
}
