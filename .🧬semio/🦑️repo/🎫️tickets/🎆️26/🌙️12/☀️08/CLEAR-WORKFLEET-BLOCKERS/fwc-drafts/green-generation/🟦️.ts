import {createHash,randomBytes} from "node:crypto";
import {mkdirSync,readdirSync,readFileSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import type {FleetFetchContextV1} from "../🟦️.ts";
import {signFleetDocumentV1} from "../../../../🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {fleetInstallManifestV1} from "../📦️install/🟦️.ts";
import {BUILT_ARTIFACTS_POLICY_V1,builtArtifactsInputsV1,type BuiltArtifactsManifestV1} from "../🏗️built-artifacts/🟦️.ts";
import {FLEET_SETUP_POLICY_V1,setupClassV1,setupHostV1,setupKeyPartsV1,type SetupHostV1} from "../🧰️setup/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🟢️ The authored limits, names and the install-source switch of green generations.
 * @see ./🧬️schema/🔣️.json */
export const GREEN_GENERATION_POLICY_V1=schema.definitions.Policy.const;
const policy=GREEN_GENERATION_POLICY_V1,texts=schema.definitions.Texts.const,reasons=schema.definitions.Reasons.const;

/** 🧾️ What a successful install binds: the source cut, the host class, the toolchain, the generation, the digests of the payload, the smoke it passed and who published when. */
type GreenArtifactV1=Readonly<{name:string;sha256:string;bytes:number}>;
export type GreenReceiptV1=Readonly<{version:1;triple:string;kind:"native-repo";name:string;sourceClosure:string;identity:string;toolchain:string;generation:string;binary:GreenArtifactV1;release:GreenArtifactV1;dispatcher?:GreenArtifactV1;smoke:Readonly<{help:boolean;toolDispatch:boolean}>;contracts:Readonly<Record<string,string>>;publishedAtMs:number;publisher:string;signature:Readonly<{origin:string;value:string}>}>;

/** 🧾️ A receipt before it is signed: everything the signature covers. */
export type GreenReceiptBodyV1=Omit<GreenReceiptV1,"signature">;
/** 🎯️ What a consumer needs: a source cut it prefers when one is published, the instant before which no generation counts, and the digests of the contract files of its checkout (every one must equal the receipt's, so only generations that the checkout does not refuse with `[stale-binary-contract]` count). */
export type GreenNeedV1=Readonly<{sourceClosure?:string;notBeforeMs?:number;contracts?:Readonly<Record<string,string>>}>;
/** 🔢️ What the selection decides: `adopt` (install the first of `order`, the rest are fallbacks), `current` (the installed binary already is the first) or `build` (nothing usable, `reason` says why). `order` holds payload identities. */
export type GreenDecisionV1=Readonly<{action:"adopt"|"current"|"build";order:readonly string[];reason?:string}>;

/** 🗣️ Fills one text of the catalogue in one language; without a resolvable language both are printed. */
export function greenTextV1(key:keyof typeof texts,values:Readonly<Record<string,string>>,environment:Readonly<Record<string,string|undefined>>=process.env):string{
 const row=texts[key],fill=(text:string)=>text.replace(/\{(\w+)\}/gu,(_all,name:string)=>values[name]??`{${name}}`),language=environment.SEMIO_LANGUAGE;
 return language==="de"?fill(row.de):language==="en"?fill(row.en):`${fill(row.en)} / ${fill(row.de)}`;
}

/** 🏷️ The host class a generation belongs to: OS, architecture and libc, the same class every other built artifact of the fleet is keyed by. */
export const greenTripleV1=(host:SetupHostV1=setupHostV1()):string|undefined=>setupClassV1("host",host)?.tag;

/** ✅️ Whether a value is a receipt of the schema. */
export function greenReceiptValidV1(value:unknown):value is GreenReceiptV1{
 if(validateJsonSchemaSubset(schema.definitions.Receipt,value,schema).length)return false;
 const row=value as GreenReceiptV1;
 if(row.dispatcher===undefined)return true;
 return row.dispatcher.sha256!==row.binary.sha256&&(
  row.binary.name==="repo"&&row.dispatcher.name==="repo-dispatch"
  ||row.binary.name==="repo.exe"&&row.dispatcher.name==="repo-dispatch.exe"
 );
}

/** 📦️ The exact ordered payload authenticated by a Green receipt. */
export function greenPayloadArtifactsV1(row:Pick<GreenReceiptV1,"binary"|"release"|"dispatcher">):readonly GreenArtifactV1[]{
 return [row.binary,row.release,...row.dispatcher?[row.dispatcher]:[]];
}

/** 🔑️ Identifies the attested bundle. Single-binary releases use the original binary identity. */
export const greenPayloadIdentityV1=(row:Pick<GreenReceiptV1,"binary"|"release"|"dispatcher">):string=>row.dispatcher===undefined?row.binary.sha256:row.release.sha256;

const usable=(row:GreenReceiptV1)=>row.smoke.help&&row.smoke.toolDispatch;
const newest=(left:GreenReceiptV1,right:GreenReceiptV1)=>right.publishedAtMs-left.publishedAtMs||greenPayloadIdentityV1(left).localeCompare(greenPayloadIdentityV1(right));

/** 🧮️ Ranks verified receipts of the host class by compatible contracts, preferred source cut and descending publication time. A stale frontend excludes receipts whose frontend or age cannot repair it.
 * @see ./🧪️tests/🔣️.json @see ./🧪️tests/🐍️.py */
export function greenSelectV1(input:Readonly<{receipts:readonly GreenReceiptV1[];verified:ReadonlySet<string>;triple:string;installedBinary?:string;installedRelease?:string;installedStale?:boolean;need?:GreenNeedV1;nowMs:number}>):GreenDecisionV1{
 const need=input.need??{},floor=need.notBeforeMs??0,installedAt=input.installedStale===true&&input.installedBinary!==undefined?Math.max(0,...input.receipts.filter(row=>row.binary.sha256===input.installedBinary).map(row=>row.publishedAtMs)):0;
 const stages:readonly [string,(row:GreenReceiptV1)=>boolean][]=[["none",row=>row.triple===input.triple],["notGreen",usable],["badSignature",row=>greenReceiptVerifiedV1(row,input.verified)],["tooOld",row=>input.nowMs-row.publishedAtMs<=policy.maximumAgeMilliseconds],["notAfter",row=>row.publishedAtMs>=floor],["incompatible",row=>need.contracts===undefined||Object.entries(need.contracts).every(([path,digest])=>row.contracts[path]===digest)],["noNewer",row=>input.installedStale!==true||(row.binary.sha256!==input.installedBinary&&row.publishedAtMs>installedAt)]];
 let rows=[...input.receipts];
 for(const [reason,keep] of stages){rows=rows.filter(keep);if(rows.length===0)return {action:"build",order:[],reason};}
 rows.sort((left,right)=>Number(need.sourceClosure!==undefined&&right.sourceClosure===need.sourceClosure)-Number(need.sourceClosure!==undefined&&left.sourceClosure===need.sourceClosure)||newest(left,right));
 const order=[...new Set(rows.map(greenPayloadIdentityV1))];
 const installed=rows[0]!.dispatcher===undefined?input.installedBinary:input.installedRelease;
 return {action:installed===order[0]?"current":"adopt",order};
}

const directoryOf=(storeRoot:string,triple:string)=>join(storeRoot,...policy.directory,triple);

/** 📖️ The receipts of one host class in the group store, newest file names first, bounded in count and size; a file that is oversized, unparsable or not of the schema is skipped, never trusted. */
export function greenReceiptsV1(storeRoot:string|undefined,triple:string):readonly GreenReceiptV1[]{
 if(storeRoot===undefined)return [];
 const directory=directoryOf(storeRoot,triple),rows:GreenReceiptV1[]=[];
 let names:string[];
 try{names=readdirSync(directory).filter(name=>name.endsWith(policy.receiptSuffix)).sort().reverse().slice(0,policy.maximumReceipts);}catch{return [];}
 for(const name of names)try{
  const path=join(directory,name);
  if(statSync(path).size>policy.maximumReceiptBytes)continue;
  const value=JSON.parse(readFileSync(path,"utf8")) as unknown;
  if(greenReceiptValidV1(value)&&value.triple===triple)rows.push(value);
 }catch{}
 return rows;
}

/** 🔑️ Whether the fleet holds the payload record a receipt names: the setup record of the built-artifacts of its source cut and toolchain in its host class. */
export async function greenPayloadPresentV1(context:FleetFetchContextV1,receipt:Pick<GreenReceiptV1,"kind"|"name"|"sourceClosure"|"identity"|"binary"|"release"|"dispatcher">,host:SetupHostV1=setupHostV1()):Promise<boolean>{
 const klass=setupClassV1("host",host);
 if(klass===undefined||context.storeRoot===undefined)return false;
 const inputs=builtArtifactsInputsV1(receipt),parts=setupKeyPartsV1(`${BUILT_ARTIFACTS_POLICY_V1.taskPrefix}:${receipt.kind}:${receipt.name}`,inputs,"host",[...greenPayloadArtifactsV1(receipt).map(artifact=>artifact.name),BUILT_ARTIFACTS_POLICY_V1.manifestName],klass);
 return await fleetInstallManifestV1(context,parts.key,FLEET_SETUP_POLICY_V1.space)!==undefined;
}

/** 📤️ Publishes a receipt: written beside its siblings by temporary file and rename (a reader never sees half a file), only when it is green and of the schema and its payload record is in the fleet; the oldest beyond `keepReceipts` are removed. Never throws: the install that published goes on whatever the store says. */
export async function greenPublishV1(context:FleetFetchContextV1,receipt:GreenReceiptV1,host?:SetupHostV1,present:(context:FleetFetchContextV1,receipt:GreenReceiptV1,host?:SetupHostV1)=>Promise<boolean>=greenPayloadPresentV1):Promise<Readonly<{published:boolean;reason?:string}>>{
 try{
  if(context.storeRoot===undefined)return {published:false,reason:reasons.noStore};
  if(!greenReceiptValidV1(receipt)||!usable(receipt))return {published:false,reason:reasons.notGreen};
  if(greenReceiptsV1(context.storeRoot,receipt.triple).some(row=>greenPayloadIdentityV1(row)===greenPayloadIdentityV1(receipt)))return {published:false,reason:reasons.alreadyPublished};
  if(!await present(context,receipt,host))return {published:false,reason:reasons.noRecord};
  const directory=directoryOf(context.storeRoot,receipt.triple),name=`${String(receipt.publishedAtMs).padStart(policy.timeDigits,"0")}-${greenPayloadIdentityV1(receipt).slice(0,16)}${policy.receiptSuffix}`,temporary=join(directory,`.${name}.${randomBytes(6).toString("hex")}.tmp`);
  mkdirSync(directory,{recursive:true});
  try{writeFileSync(temporary,JSON.stringify(receipt)+"\n",{flag:"wx"});renameSync(temporary,join(directory,name));}catch(error){rmSync(temporary,{force:true});throw error;}
  for(const old of readdirSync(directory).filter(entry=>entry.endsWith(policy.receiptSuffix)&&!entry.startsWith(".")).sort().reverse().slice(policy.keepReceipts))rmSync(join(directory,old),{force:true});
  return {published:true};
 }catch(error){return {published:false,reason:String((error as Error)?.message??error).slice(0,200)};}
}

/** 🧾️ The receipt of a finished build: the manifest that travels with the built artifacts, the digests of the binary and the release receipt next to it as they lie on disk, the toolchain the release receipt names, the generation that was installed, the smoke it passed and the publisher. */
export function greenReceiptOfBuildV1(input:Readonly<{manifest:BuiltArtifactsManifestV1;releaseReceipt:Readonly<{toolchainIdentity?:string;dispatcher?:GreenArtifactV1}>;generation:string;triple:string;publisher:string;nowMs:number;smoke:GreenReceiptV1["smoke"];contracts:GreenReceiptV1["contracts"]}>):GreenReceiptBodyV1|undefined{
 const [binary,release,dispatcher]=input.manifest.artifacts,expected=input.releaseReceipt.dispatcher;
 if(binary===undefined||release===undefined||input.releaseReceipt.toolchainIdentity===undefined||input.manifest.artifacts.length!==(expected===undefined?2:3))return undefined;
 if(expected&&(dispatcher?.path!==expected.name||dispatcher.sha256!==expected.sha256||dispatcher.bytes!==expected.bytes))return undefined;
 const row:GreenReceiptBodyV1={version:1,triple:input.triple,kind:input.manifest.kind as "native-repo",name:input.manifest.name,sourceClosure:input.manifest.sourceClosure,identity:input.manifest.identity,toolchain:input.releaseReceipt.toolchainIdentity,generation:input.generation,binary:{name:binary.path,sha256:binary.sha256,bytes:binary.bytes},release:{name:release.path,sha256:release.sha256,bytes:release.bytes},...expected?{dispatcher:expected}:{},smoke:input.smoke,contracts:input.contracts,publishedAtMs:input.nowMs,publisher:input.publisher};
 return greenReceiptValidV1({...row,signature:{origin:"-",value:"-"}})?row:undefined;
}

const canonical=(value:unknown):string=>Array.isArray(value)?`[${value.map(canonical).join(",")}]`:typeof value==="object"&&value!==null?`{${Object.keys(value).sort().map(key=>`${JSON.stringify(key)}:${canonical((value as Record<string,unknown>)[key])}`).join(",")}}`:JSON.stringify(value);

/** 🔏️ The exact text a receipt signature covers: the canonical JSON (sorted keys) of the receipt without its signature. A pure function.
 * @see ./🧪️tests/🔣️.json */
export const greenReceiptTextV1=(body:GreenReceiptBodyV1):string=>canonical(body);

/** 🖋️ Signs a receipt body with the fleet identity of this machine (the same document signature as the install packs); `undefined` when the machine holds no identity key. */
export function greenSignV1(root:string,body:GreenReceiptBodyV1):GreenReceiptV1|undefined{
 const signed=signFleetDocumentV1(root,policy.signatureRole as "cache-write",policy.signatureLabel,greenReceiptTextV1(body));
 return signed===undefined?undefined:{...body,signature:{origin:signed.origin,value:signed.signature}};
}

const verificationKey=(origin:string,signature:string,text:string)=>createHash("sha256").update(JSON.stringify([origin,signature,text])).digest("hex");
/** 🧷️ Checks that this exact receipt content was verified under its signed origin. */
export function greenReceiptVerifiedV1({signature,...body}:GreenReceiptV1,verified:ReadonlySet<string>):boolean{
 return verified.has(verificationKey(signature.origin,signature.value,greenReceiptTextV1(body)));
}

/** 🔍️ The verified origin, signature and exact canonical receipt content for each accepted candidate. */
export async function greenVerifiedV1(verify:(origin:string,text:string,signature:string)=>Promise<boolean>,receipts:readonly GreenReceiptV1[]):Promise<ReadonlySet<string>>{
 const out=new Set<string>();
 for(const {signature,...body} of receipts){
  try{
   const text=greenReceiptTextV1(body);
   if(await verify(signature.origin,text,signature.value))out.add(verificationKey(signature.origin,signature.value,text));
  }catch{}
 }
 return out;
}
