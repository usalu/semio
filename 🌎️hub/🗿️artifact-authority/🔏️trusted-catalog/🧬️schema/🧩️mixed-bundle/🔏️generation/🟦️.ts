import {createHash} from "node:crypto";
import policy from "./🔣️.json" with {type:"json"};

const wellFormed=(s:string)=>{for(let i=0;i<s.length;i++){const c=s.charCodeAt(i);if(c>=0xd800&&c<=0xdbff){const n=s.charCodeAt(++i);if(!(n>=0xdc00&&n<=0xdfff))return false;}else if(c>=0xdc00&&c<=0xdfff)return false;}return true;};
const canonical=(value:unknown):string=>{
 if(value===null)return "null";
 if(typeof value==="boolean")return value?"true":"false";
 if(typeof value==="number"){if(!Number.isSafeInteger(value)||value<0)throw Error("Noncanonical number");return String(value);}
 if(typeof value==="string"){if(!wellFormed(value))throw Error("Noncanonical text");return JSON.stringify(value);}
 if(Array.isArray(value))return `[${value.map(canonical).join(",")}]`;
 if(typeof value==="object"&&Object.getPrototypeOf(value)===Object.prototype){const row=value as Record<string,unknown>,keys=Object.keys(row).sort((a,b)=>Buffer.compare(Buffer.from(a),Buffer.from(b)));return `{${keys.map(k=>`${canonical(k)}:${canonical(row[k])}`).join(",")}}`;}
 throw Error("Noncanonical JSON value");
};

/** 🧮️ Commits the selected mixed profile's exact package and target records, without granting custody. */
export function trustedMixedProfileGenerationV1(value:unknown,profileId:string):string{
 const bundle=structuredClone(value) as {schemaVersion:number;profiles:{id:string;selectedClosure:{pluginId:string;packageId:string;version:string}[];selectedClosureSha256:string;openTargets:unknown[]}[];packages:({pluginId:string;packageId:string;version:string;group?:unknown})[]};
 if(bundle.schemaVersion!==5||!Array.isArray(bundle.profiles)||!Array.isArray(bundle.packages))throw Error("Mixed bundle required");const matches=bundle.profiles.filter(p=>p.id===profileId);if(matches.length!==1)throw Error("Unique profile required");const profile=matches[0];if(!/^[a-f0-9]{64}$/u.test(profile.selectedClosureSha256)||!Array.isArray(profile.selectedClosure)||!Array.isArray(profile.openTargets))throw Error("Closed profile required");
 const chunks:Buffer[]=[Buffer.from(policy.properties.domain.const,"utf8")];const count=(n:number)=>{if(!Number.isSafeInteger(n)||n<0||n>0xffffffff)throw Error("Frame count");const b=Buffer.alloc(4);b.writeUInt32BE(n);chunks.push(b);},field=(v:Uint8Array)=>{const b=Buffer.alloc(8);b.writeBigUInt64BE(BigInt(v.length));chunks.push(b,Buffer.from(v));},text=(v:string)=>{if(!wellFormed(v))throw Error("Frame text");field(Buffer.from(v,"utf8"));};
 text(profile.id);field(Buffer.from(profile.selectedClosureSha256,"hex"));count(profile.selectedClosure.length);
 for(const identity of profile.selectedClosure){const found=bundle.packages.filter(p=>p.pluginId===identity.pluginId&&p.packageId===identity.packageId&&p.version===identity.version);if(found.length!==1)throw Error("Unique closure package required");text(found[0].group===undefined?"singleton":"group");text(canonical(found[0]));}
 count(profile.openTargets.length);for(const target of profile.openTargets)text(canonical(target));return createHash("sha256").update(Buffer.concat(chunks)).digest("hex");
}

/** ✅️ Rejects an unverified mixed profile generation without granting artifact custody. */
export function verifyTrustedMixedProfileGenerationV1(value:unknown,profileId:string):void{
 const bundle=value as {profiles?:{id:string;generationId:string}[]},profiles=bundle?.profiles?.filter(profile=>profile.id===profileId)??[];
 if(profiles.length!==1||profiles[0].generationId!==trustedMixedProfileGenerationV1(value,profileId))throw Error("Mixed profile generation differs");
}
