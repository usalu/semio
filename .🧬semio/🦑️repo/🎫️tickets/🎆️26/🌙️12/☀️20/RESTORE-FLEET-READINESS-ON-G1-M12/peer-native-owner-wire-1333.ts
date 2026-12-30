import {createPublicKey} from "node:crypto";
import {resolve} from "node:path";
import schema from "./peer-native-owner-wire-1333.schema.json" with {type:"json"};

const {validateJsonSchemaSubset}=await import(resolve("🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts"));
const {verifyFleetDocumentV1}=await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts"));
const owners=["roster","workerObservation","workerFleet","workerSummary","storeGate"] as const;
export const PEER_POLICY_LABEL="native-policy-expected-store-gate-v2";
export type PeerNativeEvidence=Readonly<{version:2;binarySha256:string;sourceCutSha256:string;nativeSourceDigest:string;policies:Readonly<Record<(typeof owners)[number],string>>}>;
export type PeerNativeAuthority=Readonly<{version:2;group:string;issuer:string;issuedAtMs:number;expiresAtMs:number;expected:PeerNativeEvidence}>;
type CurrentCut=Readonly<{group:string;issuer:string;authorityKey:string;acceptedSourceCutSha256:string;maximumAgeMs:number;isCurrent:()=>boolean}>;

/** 📋 Canonical evidence bytes for the five-owner qualification wire. */
function evidenceText(row:PeerNativeEvidence):string{
 return JSON.stringify({version:row.version,binarySha256:row.binarySha256,sourceCutSha256:row.sourceCutSha256,nativeSourceDigest:row.nativeSourceDigest,
  policies:Object.fromEntries(owners.map(owner=>[owner,row.policies[owner]]))});
}

/** 🔏 Canonical signed authority text for the peer candidate. */
export function peerAuthorityText(row:PeerNativeAuthority):string{
 return JSON.stringify({version:row.version,group:row.group,issuer:row.issuer,issuedAtMs:row.issuedAtMs,expiresAtMs:row.expiresAtMs,expected:JSON.parse(evidenceText(row.expected))});
}

/** 🛡️ Verify exact runtime owner evidence against signed expectations and current cut. */
export async function qualifiesPeerOwner(document:string,signature:string,observed:unknown,authority:CurrentCut,clock:()=>number=Date.now):Promise<boolean>{
 try{
  if(Buffer.byteLength(document)>8192||!/^[A-Za-z0-9_-]{86}$/u.test(signature)||Buffer.from(signature,"base64url").toString("base64url")!==signature)return false;
  const signed:unknown=JSON.parse(document);
  if(validateJsonSchemaSubset(schema.definitions.Authority,signed,schema).length||validateJsonSchemaSubset(schema.definitions.Evidence,observed,schema).length)return false;
  const row=signed as PeerNativeAuthority,trust={...authority};
  if(peerAuthorityText(row)!==document||trust.issuer!==trust.group+"-server"||row.group!==trust.group||row.issuer!==trust.issuer||
    row.expected.sourceCutSha256!==trust.acceptedSourceCutSha256||evidenceText(observed as PeerNativeEvidence)!==evidenceText(row.expected))return false;
  const current=()=>{
   const now=clock();
   return Number.isSafeInteger(now)&&Number.isSafeInteger(trust.maximumAgeMs)&&trust.maximumAgeMs>0&&row.issuedAtMs<=now&&now<row.expiresAtMs&&
    row.expiresAtMs-row.issuedAtMs<=trust.maximumAgeMs&&trust.isCurrent()===true;
  };
  if(!current())return false;
  const encoded=Buffer.from(trust.authorityKey,"base64url");
  if(encoded.toString("base64url")!==trust.authorityKey)return false;
  const key=createPublicKey({key:encoded,format:"der",type:"spki"});
  if(key.asymmetricKeyType!=="ed25519")return false;
  const registry={
   refresh:async()=>{},
   learn:async()=>{throw Error("Peer native policy authority must already be pinned");},
   key:(origin:string,role:string)=>origin===trust.issuer&&role==="admin"?key:undefined,
   groupOf:(origin:string)=>origin===trust.issuer?trust.group:undefined,
   status:(origin:string)=>({status:origin===trust.issuer?"ok" as const:"invalid" as const}),
   origins:()=>({[trust.issuer]:{status:"ok" as const}}),
  };
  if(!await verifyFleetDocumentV1(registry,row.issuer,"admin",PEER_POLICY_LABEL,document,signature)||!current())return false;
  return !validateJsonSchemaSubset(schema.definitions.Evidence,observed,schema).length&&
    evidenceText(observed as PeerNativeEvidence)===evidenceText(row.expected);
 }catch{return false;}
}
