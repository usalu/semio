import {join} from "node:path";
import {Blake3Hasher} from "@semio-tech/framework-hash";
import {type FileObservationControlV1} from "@semio-tech/framework-filesystem/observation";
import {validateJsonSchemaSubset} from "@semio-tech/schema-validator-ts";
import {trustedCatalogByteClaimV1} from "../../../../🏗️bootstrap/🧾️provenance/🟦️.ts";
import {readTrustedReleaseFactoryRosterV1,type TrustedReleaseFactoryExpectationV1,type TrustedReleaseFactoryMemberV1} from "../🧩️factory-roster/🟦️.ts";
import schema from "./🔣️.json" with {type:"json"};

type DescriptorFileV1=TrustedReleaseFactoryMemberV1["descriptorFile"];
type TransportFactoryV1=Readonly<Pick<TrustedReleaseFactoryMemberV1,"component"|"package"|"apps"|"componentFile"|"descriptorFile"|"receipt">&{browserActor:TrustedReleaseFactoryMemberV1["actor"]}>;
export type TrustedReleaseGroupTransportV1=Readonly<{version:1;sourceCutDigest:string;pluginId:string;packageId:string;descriptor:DescriptorFileV1;codecOwner:string;factories:readonly TransportFactoryV1[]}>;

const pathKey=(path:string)=>path.replace(/[A-Z]/gu,char=>char.toLowerCase());
const canonicalPath=(value:string)=>!value.startsWith("/")&&!/[\\:\u0000-\u001f\u007f]/u.test(value)&&value.split("/").every(part=>part!==""&&part!=="."&&part!=="..");

/** 📦️ Projects a verified release roster and its privately held bundle bytes into a portable grouped asset packet. */
export async function observeTrustedReleaseGroupTransportV1(root:string,descriptor:DescriptorFileV1,value:unknown,expected:TrustedReleaseFactoryExpectationV1,control:FileObservationControlV1):Promise<TrustedReleaseGroupTransportV1>{
 const group=readTrustedReleaseFactoryRosterV1(value,expected),merged=Object.freeze({...descriptor});
 const factories=Object.freeze(group.members.map(({component,package:pkg,apps,componentFile,descriptorFile,receipt,actor:browserActor})=>Object.freeze({component,package:pkg,apps,componentFile,descriptorFile,receipt,browserActor})));
 const transport=Object.freeze({version:1 as const,sourceCutDigest:group.sourceCutDigest,pluginId:group.pluginId,packageId:group.packageId,descriptor:merged,codecOwner:group.codecOwner,factories});
 const violations=validateJsonSchemaSubset(schema,transport);
 if(violations.length)throw Error("Invalid trusted factory transport: "+JSON.stringify(violations));
 if(!canonicalPath(merged.path)||merged.sha256!==group.descriptorSha256||factories.some(row=>[row.componentFile.path,row.descriptorFile.path,row.browserActor.path].some(path=>pathKey(path)===pathKey(merged.path))))throw Error("Exact private merged descriptor required for trusted factory transport");
 const verify=async(file:DescriptorFileV1,componentBlake3?:string)=>{
  const blake3=componentBlake3===undefined?undefined:new Blake3Hasher();
  const claim=await trustedCatalogByteClaimV1(root,join(root,...file.path.split("/")),control,blake3&&((chunk)=>blake3.update(chunk)));
  if(claim.relativePath!==file.path||claim.byteLength!==file.byteLength||claim.sha256!==file.sha256||(blake3&&Buffer.from(blake3.digest()).toString("hex")!==componentBlake3))throw Error("Trusted factory transport bytes changed: "+file.path);
 };
 await verify(merged);
 for(const factory of factories){
  await verify(factory.componentFile,factory.componentFile.blake3);
  await verify(factory.descriptorFile);
  await verify(factory.browserActor);
 }
 return transport;
}
