import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import type {PeerNativeEvidence} from "./peer-native-owner-wire-1333.ts";
const {validateJsonSchemaSubset}=await import(resolve("🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts"));
const raw=await readFile(new URL("./🗑️generated/peer-native-selfcheck-schema-1348.json",import.meta.url));
if(createHash("sha256").update(raw).digest("hex")!=="efd3ee617322a4e88c18df7377bdc99a0673f88ccdff315bca04f90af70d4926")throw Error("Peer schema preimage differs");
const schema=JSON.parse(raw.toString("utf8"));
const sha=/^[0-9a-f]{64}$/u;
type ParentEvidence=Readonly<Pick<PeerNativeEvidence,"binarySha256"|"sourceCutSha256"|"nativeSourceDigest">>;

/** 🧬 Assemble an observation from a successful native child and independent parent evidence. */
export function assemblePeerNativeEvidence(stdout:string,exitCode:number,parent:ParentEvidence):PeerNativeEvidence|undefined{
 if(exitCode!==0||Buffer.byteLength(stdout)>8192)return undefined;
 try{
  const input=stdout.trim(),value:unknown=JSON.parse(input);
  if(JSON.stringify(value)!==input||validateJsonSchemaSubset(schema.definitions.PeerNativeSelfCheck,value,schema).length)return undefined;
  const source=value as {ok:boolean;digest:string|null;nativeReadinessPolicy?:{version:2;policies:PeerNativeEvidence["policies"]}};
  const {binarySha256,sourceCutSha256,nativeSourceDigest}=parent;
  if(!source.ok||source.digest!==nativeSourceDigest||!source.nativeReadinessPolicy||
    ![binarySha256,sourceCutSha256,nativeSourceDigest].every(value=>typeof value==="string"&&sha.test(value)))return undefined;
  return Object.freeze({version:2,binarySha256,sourceCutSha256,nativeSourceDigest,policies:Object.freeze({...source.nativeReadinessPolicy.policies})});
 }catch{return undefined;}
}
