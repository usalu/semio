import {isDeepStrictEqual} from "node:util";
import {validateJsonSchemaSubset} from "../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {componentReceiptValueV1} from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts";
import type {ComponentReceiptV1} from "@semio-tech/framework/component-receipt";
import {readCompletedCargoPublicationReferenceV1,type CompletedCargoPublicationReferenceV1} from "../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/📦️retention/📋️reference/🟦️.ts";
import {parseDocumentExecutionTargetBrowserActorV1} from "../../../../../🧰️framework/🔨️modules/📇️directory/🧬️schema/🌐️browser-actor/🟦️.ts";
import schema from "./🔣️.json" with {type:"json"};

export type TrustedReleaseFactoryMemberV1=Readonly<{component:string;package:string;cratePath:string;apps:readonly string[];sourceCutDigest:string;modelGeneration:string;componentFile:Readonly<{path:string;byteLength:number;sha256:string;blake3:string}>;descriptorFile:Readonly<{path:string;byteLength:number;sha256:string}>;receipt:ComponentReceiptV1;compiler:CompletedCargoPublicationReferenceV1;actor:Readonly<{kind:"closed-browser-actor";schema:string;codegenPolicy:string;path:string;byteLength:number;sha256:string;sourceComponentSha256:string;sourceDescriptorByteSha256:string;policySha256:string;importInterfaces:readonly string[]}>;actorProducerSha256:string}>;
export type TrustedReleaseFactoryRosterV1=Readonly<{version:1;sourceCutDigest:string;pluginId:string;packageId:string;descriptorSha256:string;codecOwner:string;members:readonly TrustedReleaseFactoryMemberV1[]}>;
export type TrustedReleaseFactoryExpectationV1=Readonly<Omit<TrustedReleaseFactoryRosterV1,"version">&{apps:readonly string[]}>;

const canonicalPath=(value:string)=>!value.startsWith("/")&&!/[\\:\u0000-\u001f\u007f]/u.test(value)&&value.split("/").every(part=>part!==""&&part!=="."&&part!=="..");
const distinct=(values:readonly string[])=>new Set(values).size===values.length;
const freezeData=(value:any):any=>{if(value&&typeof value==="object"){for(const child of Object.values(value))freezeData(child);Object.freeze(value);}return value;};

/** 🧾️ Checks closed roster data against independently obtained source declarations and production evidence; it does not issue artifact custody. */
export function readTrustedReleaseFactoryRosterV1(value:unknown,expected:TrustedReleaseFactoryExpectationV1):TrustedReleaseFactoryRosterV1{
 const captured=structuredClone(value);if(validateJsonSchemaSubset(schema,captured).length)throw Error("Closed trusted release factory roster required");const group=captured as TrustedReleaseFactoryRosterV1;
 if(!expected||group.sourceCutDigest!==expected.sourceCutDigest||group.pluginId!==expected.pluginId||group.packageId!==expected.packageId||group.descriptorSha256!==expected.descriptorSha256||group.codecOwner!==expected.codecOwner||!Array.isArray(expected.members)||!Array.isArray(expected.apps)||group.members.length!==expected.members.length)throw Error("Exact source and observed factory roster required");
 const members=group.members,apps=members.flatMap(row=>row.apps),bundlePaths=members.flatMap(row=>[row.componentFile.path,row.descriptorFile.path,row.actor.path]);if(!distinct(members.map(row=>row.component))||!distinct(members.map(row=>row.package))||!distinct(members.map(row=>row.package.replaceAll("-","_")))||!distinct(members.map(row=>row.cratePath))||!distinct(bundlePaths.map(path=>path.replace(/[A-Z]/gu,char=>char.toLowerCase())))||bundlePaths.some(path=>!canonicalPath(path))||!distinct(apps)||!distinct(expected.apps)||apps.length!==expected.apps.length||apps.some(app=>!expected.apps.includes(app))||!members.some(row=>row.component===group.codecOwner))throw Error("Disjoint complete apps, bundle paths and one declared codec owner required");
 for(const [index,row] of members.entries()){
  if(row.sourceCutDigest!==group.sourceCutDigest||!canonicalPath(row.cratePath)||!canonicalPath(row.actor.path)||!isDeepStrictEqual(row,expected.members[index]))throw Error("Factory differs from exact observed source and production evidence");
  const receipt=componentReceiptValueV1(row.receipt),compiler=readCompletedCargoPublicationReferenceV1(row.compiler),{path,...actor}=row.actor;
  if(receipt.profile!=="release"||receipt.pluginId!==group.pluginId||receipt.packageId!==group.packageId||compiler.mode!=="release"||compiler.kind!=="component"||!compiler.originalArtifact||compiler.originalArtifact.sha256!==receipt.wasmSha256||compiler.originalArtifact.byteLength!==receipt.wasmBytes||row.componentFile.sha256!==receipt.wasmSha256||row.componentFile.byteLength!==receipt.wasmBytes||row.descriptorFile.sha256!==receipt.semanticDescriptorSha256)throw Error("Release compiler, bundle files and component receipt must bind the same bytes");
  parseDocumentExecutionTargetBrowserActorV1(actor,{componentSha256:receipt.wasmSha256,descriptorByteSha256:receipt.semanticDescriptorSha256},"wasm");
 }
 return freezeData(group);
}

/** 🎯️ Finds the unique component of an authored app in a previously checked roster. */
export function trustedReleaseFactoryForAppV1(group:TrustedReleaseFactoryRosterV1,app:string):TrustedReleaseFactoryMemberV1{
 const rows=group.members.filter(row=>row.apps.includes(app));if(rows.length!==1)throw Error("Exactly one release factory for the app required");return rows[0]!;
}
