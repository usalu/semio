import {createHash} from "node:crypto";
import {validateJsonSchemaSubset} from "../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {componentReceiptValueV1,encodeComponentReceiptV1} from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts";
import {parseDocumentExecutionTargetBrowserActorV1} from "../../../../../../🧰️framework/🔨️modules/📇️directory/🧬️schema/🌐️browser-actor/🟦️.ts";
import type {TrustedReleaseGroupTransportV1} from "../🟦️.ts";
import transportSchema from "../🔣️.json" with {type:"json"};
import policy from "./🔣️.json" with {type:"json"};

const canonicalPath=(value:string)=>!value.startsWith("/")&&!/[\\:\u0000-\u001f\u007f]/u.test(value)&&value.split("/").every(part=>part!==""&&part!=="."&&part!=="..");
const unique=(values:readonly string[])=>new Set(values).size===values.length;
const wellFormed=(value:string)=>{for(let i=0;i<value.length;i++){const code=value.charCodeAt(i);if(code>=0xd800&&code<=0xdbff){const next=value.charCodeAt(++i);if(!(next>=0xdc00&&next<=0xdfff))return false;}else if(code>=0xdc00&&code<=0xdfff)return false;}return true;};

/** 🧮️ Frames group transport data without issuing source, byte or publication custody. */
export function trustedReleaseGroupOwnerBytesV1(value:unknown):Uint8Array{
 const captured=structuredClone(value);if(validateJsonSchemaSubset(transportSchema,captured).length)throw Error("Closed trusted group transport required");const group=captured as TrustedReleaseGroupTransportV1,factories=group.factories,apps=factories.flatMap(row=>row.apps),paths=[group.descriptor.path,...factories.flatMap(row=>[row.componentFile.path,row.descriptorFile.path,row.browserActor.path])];
 if(!unique(factories.map(row=>row.component))||!unique(factories.map(row=>row.package))||!unique(factories.map(row=>row.package.replaceAll("-","_")))||!unique(apps)||!unique(paths.map(path=>path.replace(/[A-Z]/gu,char=>char.toLowerCase())))||paths.some(path=>!canonicalPath(path))||!factories.some(row=>row.component===group.codecOwner)||apps.length>65536)throw Error("Exact disjoint group routing required");
 const chunks:Buffer[]=[Buffer.from(policy.properties.domain.const,"utf8")];
 const u64=(value:number)=>{if(!Number.isSafeInteger(value)||value<0)throw Error("Finite group frame length required");const bytes=Buffer.alloc(8);bytes.writeBigUInt64BE(BigInt(value));chunks.push(bytes);};
 const count=(value:number)=>{if(!Number.isSafeInteger(value)||value<0||value>0xffffffff)throw Error("Finite group frame count required");const bytes=Buffer.alloc(4);bytes.writeUInt32BE(value);chunks.push(bytes);};
 const field=(bytes:Uint8Array)=>{u64(bytes.byteLength);chunks.push(Buffer.from(bytes));},text=(value:string)=>{if(!wellFormed(value))throw Error("Well-formed group text required");field(Buffer.from(value,"utf8"));},digest=(value:string)=>{if(!/^[a-f0-9]{64}$/u.test(value))throw Error("Exact group digest required");field(Buffer.from(value,"hex"));};
 const file=(value:{path:string;byteLength:number;sha256:string;blake3?:string})=>{text(value.path);u64(value.byteLength);digest(value.sha256);if(value.blake3!==undefined)digest(value.blake3);};
 digest(group.sourceCutDigest);text(group.pluginId);text(group.packageId);text(group.codecOwner);file(group.descriptor);count(factories.length);
 for(const row of factories){const receipt=componentReceiptValueV1(row.receipt),{path,...actor}=row.browserActor;if(receipt.profile!=="release"||receipt.pluginId!==group.pluginId||receipt.packageId!==group.packageId||row.componentFile.sha256!==receipt.wasmSha256||row.componentFile.byteLength!==receipt.wasmBytes||row.descriptorFile.sha256!==receipt.semanticDescriptorSha256)throw Error("Group factory receipt differs");parseDocumentExecutionTargetBrowserActorV1(actor,{componentSha256:receipt.wasmSha256,descriptorByteSha256:receipt.semanticDescriptorSha256},"wasm");text(row.component);text(row.package);count(row.apps.length);for(const app of row.apps)text(app);file(row.componentFile);file(row.descriptorFile);field(Buffer.from(encodeComponentReceiptV1(receipt),"utf8"));for(const value of [actor.kind,actor.schema,actor.codegenPolicy,path])text(value);u64(actor.byteLength);for(const value of [actor.sha256,actor.sourceComponentSha256,actor.sourceDescriptorByteSha256,actor.policySha256])digest(value);count(actor.importInterfaces.length);for(const value of actor.importInterfaces)text(value);}
 return Buffer.concat(chunks);
}

/** 🔏️ Hashes the canonical group frame; callers must separately authenticate its actual source and files. */
export function trustedReleaseGroupOwnerDigestV1(value:unknown):string{return createHash("sha256").update(trustedReleaseGroupOwnerBytesV1(value)).digest("hex");}
