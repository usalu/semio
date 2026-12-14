import {createHash} from "node:crypto";
import {trustedReleaseGroupOwnerBytesV1} from "../🟦️.ts";
import type {TrustedReleaseGroupTransportV1} from "../../🟦️.ts";
import policy from "./🔣️.json" with {type:"json"};

/** 🧮️ Frames the stable selected component roster without granting source or artifact custody. */
export function trustedReleaseGroupDurableOwnerBytesV1(value:unknown):Uint8Array{
 const group=structuredClone(value) as TrustedReleaseGroupTransportV1;trustedReleaseGroupOwnerBytesV1(group);
 const chunks:Buffer[]=[Buffer.from(policy.properties.domain.const,"utf8")];
 const u64=(value:number)=>{if(!Number.isSafeInteger(value)||value<0)throw Error("Finite durable frame length required");const bytes=Buffer.alloc(8);bytes.writeBigUInt64BE(BigInt(value));chunks.push(bytes);};
 const count=(value:number)=>{if(!Number.isSafeInteger(value)||value<0||value>0xffffffff)throw Error("Finite durable frame count required");const bytes=Buffer.alloc(4);bytes.writeUInt32BE(value);chunks.push(bytes);};
 const field=(bytes:Uint8Array)=>{u64(bytes.byteLength);chunks.push(Buffer.from(bytes));},text=(value:string)=>field(Buffer.from(value,"utf8")),digest=(value:string)=>field(Buffer.from(value,"hex"));
 text(group.pluginId);text(group.packageId);digest(group.descriptor.sha256);text(group.codecOwner);count(group.factories.length);
 for(const row of group.factories){text(row.component);count(row.apps.length);for(const app of row.apps)text(app);digest(row.componentFile.sha256);u64(row.componentFile.byteLength);}
 return Buffer.concat(chunks);
}

/** 🏠️ Returns durable group identity; cut-specific evidence is checked separately. */
export function trustedReleaseGroupDurableOwnerDigestV1(value:unknown):string{return createHash("sha256").update(trustedReleaseGroupDurableOwnerBytesV1(value)).digest("hex");}
