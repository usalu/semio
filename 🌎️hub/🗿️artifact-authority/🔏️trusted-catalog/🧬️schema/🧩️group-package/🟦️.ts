import {isDeepStrictEqual} from "node:util";
import {compileJsonSchemaSubset} from "@semio-tech/schema-validator-ts";
import catalogSchema from "../🔣️.json" with {type:"json"};
import transportSchema from "../🧩️group-transport/🔣️.json" with {type:"json"};
import type {TrustedReleaseGroupTransportV1} from "../🧩️group-transport/🟦️.ts";
import {trustedReleaseGroupOwnerDigestV1} from "../🧩️group-transport/🔏️owner/🟦️.ts";
import {trustedReleaseGroupDurableOwnerDigestV1} from "../🧩️group-transport/🔏️owner/🏠️durable/🟦️.ts";

type PackageIdentityV1=Readonly<{pluginId:string;packageId:string;version:string}>;
type PackageCodecV1=Readonly<{artifactKind:string;artifactSchema:string;packSchemaHash:string}>;
type GroupedOpenTargetV1=PackageCodecV1&Readonly<{surfaceId:string;appId:string;windowKindId:string;role:"editor"|"viewer";rendererTarget:"react"|"wgpu"|"wasm";parentDialect:Readonly<{artifactKind:string;standard:string;subset:string}>;grant:Readonly<{read:boolean;write:boolean;observe:boolean}>}>;
type GroupedModuleClaimV1=Readonly<{path:string;byteLength:number;sha256:string;blake3:string}>;
export type GroupedReleaseWitnessClaimV1=Readonly<Omit<GroupedModuleClaimV1,"blake3">>;
export type TrustedBundleGroupCreationTargetV1=Readonly<{appId:string;artifactKind:string;artifactSchema:string}>;
export type TrustedBundleGroupedCommonV1=PackageIdentityV1&Readonly<{role:"plugin"|"extension";dependencies:readonly PackageIdentityV1[];executionProtocol:Readonly<{appChannelVersion:number}>;nativeCodecs:readonly PackageCodecV1[];openTargets:readonly GroupedOpenTargetV1[];creationTarget?:TrustedBundleGroupCreationTargetV1}>;
export type TrustedBundleGroupedPackageV1=TrustedBundleGroupedCommonV1&Readonly<{groupOwnerSha256:string;groupEvidenceSha256:string;group:TrustedReleaseGroupTransportV1;pluginModule:GroupedModuleClaimV1;releaseWitness:GroupedReleaseWitnessClaimV1}>;

const contract=compileJsonSchemaSubset(catalogSchema.$defs.TrustedBundleGroupedPackageV1,catalogSchema,[transportSchema]);
const pathKey=(value:string)=>value.replace(/[A-Z]/gu,char=>char.toLowerCase());
function freezeData<T>(value:T):T {
 if(value&&typeof value==="object"){for(const child of Object.values(value))freezeData(child);Object.freeze(value);}
 return value;
}

/** 🛂️ Checks a grouped catalog row against independently verified source, transport and module observations. */
export function readTrustedBundleGroupedPackageV1(value:unknown,expectedCommon:TrustedBundleGroupedCommonV1,expectedGroup:TrustedReleaseGroupTransportV1,expectedModule:GroupedModuleClaimV1,expectedWitness:GroupedReleaseWitnessClaimV1):TrustedBundleGroupedPackageV1{
 const captured=structuredClone(value);
 if(contract.validate(captured).length)throw Error("Closed trusted grouped package required");
 const row=captured as TrustedBundleGroupedPackageV1,{groupOwnerSha256,groupEvidenceSha256,group,pluginModule,releaseWitness,...common}=row;
 if(!isDeepStrictEqual(common,expectedCommon)||!isDeepStrictEqual(group,expectedGroup)||!isDeepStrictEqual(pluginModule,expectedModule)||!isDeepStrictEqual(releaseWitness,expectedWitness))throw Error("Trusted grouped package differs from verified production evidence");
 if(row.pluginId!==group.pluginId||row.packageId!==group.packageId||groupOwnerSha256!==trustedReleaseGroupDurableOwnerDigestV1(group)||groupEvidenceSha256!==trustedReleaseGroupOwnerDigestV1(group))throw Error("Exact durable and evidence identities required for trusted grouped package");
 const apps=new Set(group.factories.flatMap(factory=>factory.apps));
 if(row.openTargets.some(target=>!apps.has(target.appId)))throw Error("Trusted grouped open target has no authenticated app");
 const creation=row.creationTarget;
 if(creation&&row.openTargets.filter(target=>target.role==="editor"&&target.grant.write&&target.appId===creation.appId&&target.artifactKind===creation.artifactKind&&target.artifactSchema===creation.artifactSchema).length!==1)throw Error("Trusted grouped creation must select one verified writable target");
 const paths=[group.descriptor.path,...group.factories.flatMap(factory=>[factory.componentFile.path,factory.descriptorFile.path,factory.browserActor.path])];
 for(const path of [pluginModule.path,releaseWitness.path]){
  const key=pathKey(path);
  if(path.startsWith("/")||/[\\:\u0000-\u001f\u007f]/u.test(path)||path.split("/").some(part=>!part||part==="."||part==="..")||paths.some(path=>pathKey(path)===key))throw Error("Distinct physical grouped module and witness paths required");
  paths.push(path);
 }
 return freezeData(row);
}

/** 🧱️ Frames the grouped package row from the exact observed production inputs. */
export function buildTrustedBundleGroupedPackageV1(common:TrustedBundleGroupedCommonV1,group:TrustedReleaseGroupTransportV1,pluginModule:GroupedModuleClaimV1,releaseWitness:GroupedReleaseWitnessClaimV1):TrustedBundleGroupedPackageV1{
 const row={...common,groupOwnerSha256:trustedReleaseGroupDurableOwnerDigestV1(group),groupEvidenceSha256:trustedReleaseGroupOwnerDigestV1(group),group,pluginModule,releaseWitness};
 return readTrustedBundleGroupedPackageV1(row,common,group,pluginModule,releaseWitness);
}
