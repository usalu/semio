import {randomBytes} from "node:crypto";
import {mkdirSync,readdirSync,readFileSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import type {FleetFetchContextV1} from "../🟦️.ts";
import {fleetInstallManifestV1} from "../📦️install/🟦️.ts";
import {BUILT_ARTIFACTS_POLICY_V1,builtArtifactsInputsV1,type BuiltArtifactsManifestV1} from "../🏗️built-artifacts/🟦️.ts";
import {FLEET_SETUP_POLICY_V1,setupClassV1,setupHostV1,setupKeyPartsV1,type SetupHostV1} from "../🧰️setup/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🟢️ The authored limits, names and the install-source switch of green generations.
 * @see ./🧬️schema/🔣️.json */
export const GREEN_GENERATION_POLICY_V1=schema.definitions.Policy.const;
const policy=GREEN_GENERATION_POLICY_V1,texts=schema.definitions.Texts.const,reasons=schema.definitions.Reasons.const;

/** 🧾️ What a successful install binds: the source cut, the host class, the toolchain, the generation, the digests of the payload, the smoke it passed and who published when. */
export type GreenReceiptV1=Readonly<{version:1;triple:string;kind:"native-repo";name:string;sourceClosure:string;identity:string;toolchain:string;generation:string;binary:Readonly<{name:string;sha256:string;bytes:number}>;release:Readonly<{name:string;sha256:string;bytes:number}>;smoke:Readonly<{help:boolean;toolDispatch:boolean}>;contracts:Readonly<Record<string,string>>;publishedAtMs:number;publisher:string}>;
/** 🎯️ What a consumer needs: a source cut it prefers when one is published, the instant before which no generation counts, and the digests of the contract files of its checkout (every one must equal the receipt's, so only generations that the checkout does not refuse with `[stale-binary-contract]` count). */
export type GreenNeedV1=Readonly<{sourceClosure?:string;notBeforeMs?:number;contracts?:Readonly<Record<string,string>>}>;
/** 🔢️ What the selection decides: `adopt` (install the first of `order`, the rest are fallbacks), `current` (the installed binary already is the first) or `build` (nothing usable, `reason` says why). `order` holds binary digests. */
export type GreenDecisionV1=Readonly<{action:"adopt"|"current"|"build";order:readonly string[];reason?:string}>;

/** 🗣️ Fills one text of the catalogue in one language; without a resolvable language both are printed. */
export function greenTextV1(key:keyof typeof texts,values:Readonly<Record<string,string>>,environment:Readonly<Record<string,string|undefined>>=process.env):string{
 const row=texts[key],fill=(text:string)=>text.replace(/\{(\w+)\}/gu,(_all,name:string)=>values[name]??`{${name}}`),language=environment.SEMIO_LANGUAGE;
 return language==="de"?fill(row.de):language==="en"?fill(row.en):`${fill(row.en)} / ${fill(row.de)}`;
}

/** 🏷️ The host class a generation belongs to: OS, architecture and libc, the same class every other built artifact of the fleet is keyed by. */
export const greenTripleV1=(host:SetupHostV1=setupHostV1()):string|undefined=>setupClassV1("host",host)?.tag;

/** ✅️ Whether a value is a receipt of the schema. */
export const greenReceiptValidV1=(value:unknown):value is GreenReceiptV1=>validateJsonSchemaSubset(schema.definitions.Receipt,value,schema).length===0;

const usable=(row:GreenReceiptV1)=>row.smoke.help&&row.smoke.toolDispatch;
const newest=(left:GreenReceiptV1,right:GreenReceiptV1)=>right.publishedAtMs-left.publishedAtMs||(left.binary.sha256<right.binary.sha256?-1:left.binary.sha256>right.binary.sha256?1:0);

/** 🧮️ The one rule of selection: of the receipts of this host class, only those that passed their smoke, are not older than the maximum age and not older than the floor, and (when the checkout's contract digests are given) were built against exactly those contract files count. With `installedStale` (the installed binary was refused for the checkout's contract) the installed binary and every receipt not newer than the installed one's own are dropped, so the installed generation is never `current` and a reinstall never loops on it. A receipt of the needed source cut comes first, then the newest first (ties by binary digest); a binary twice is listed once. The installed binary being the first one means `current`; no receipt left means `build` with the first reason that emptied the list. A pure function.
 * @see ./🧪️tests/🔣️.json @see ./🧪️tests/🐍️.py */
export function greenSelectV1(input:Readonly<{receipts:readonly GreenReceiptV1[];triple:string;installedBinary?:string;installedStale?:boolean;need?:GreenNeedV1;nowMs:number}>):GreenDecisionV1{
 const need=input.need??{},floor=need.notBeforeMs??0,installedAt=input.installedStale===true&&input.installedBinary!==undefined?Math.max(0,...input.receipts.filter(row=>row.binary.sha256===input.installedBinary).map(row=>row.publishedAtMs)):0;
 const stages:readonly [string,(row:GreenReceiptV1)=>boolean][]=[["none",row=>row.triple===input.triple],["notGreen",usable],["tooOld",row=>input.nowMs-row.publishedAtMs<=policy.maximumAgeMilliseconds],["notAfter",row=>row.publishedAtMs>=floor],["incompatible",row=>need.contracts===undefined||Object.entries(need.contracts).every(([path,digest])=>row.contracts[path]===digest)],["noNewer",row=>input.installedStale!==true||(row.binary.sha256!==input.installedBinary&&row.publishedAtMs>installedAt)]];
 let rows=[...input.receipts];
 for(const [reason,keep] of stages){rows=rows.filter(keep);if(rows.length===0)return {action:"build",order:[],reason};}
 rows.sort((left,right)=>Number(need.sourceClosure!==undefined&&right.sourceClosure===need.sourceClosure)-Number(need.sourceClosure!==undefined&&left.sourceClosure===need.sourceClosure)||newest(left,right));
 const order=[...new Set(rows.map(row=>row.binary.sha256))];
 return {action:input.installedBinary===order[0]?"current":"adopt",order};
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
export async function greenPayloadPresentV1(context:FleetFetchContextV1,receipt:Pick<GreenReceiptV1,"kind"|"name"|"sourceClosure"|"identity"|"binary"|"release">,host:SetupHostV1=setupHostV1()):Promise<boolean>{
 const klass=setupClassV1("host",host);
 if(klass===undefined||context.storeRoot===undefined)return false;
 const inputs=builtArtifactsInputsV1(receipt),parts=setupKeyPartsV1(`${BUILT_ARTIFACTS_POLICY_V1.taskPrefix}:${receipt.kind}:${receipt.name}`,inputs,"host",[receipt.binary.name,receipt.release.name,BUILT_ARTIFACTS_POLICY_V1.manifestName],klass);
 return await fleetInstallManifestV1(context,parts.key,FLEET_SETUP_POLICY_V1.space)!==undefined;
}

/** 📤️ Publishes a receipt: written beside its siblings by temporary file and rename (a reader never sees half a file), only when it is green and of the schema and its payload record is in the fleet; the oldest beyond `keepReceipts` are removed. Never throws: the install that published goes on whatever the store says. */
export async function greenPublishV1(context:FleetFetchContextV1,receipt:GreenReceiptV1,host?:SetupHostV1,present:(context:FleetFetchContextV1,receipt:GreenReceiptV1,host?:SetupHostV1)=>Promise<boolean>=greenPayloadPresentV1):Promise<Readonly<{published:boolean;reason?:string}>>{
 try{
  if(context.storeRoot===undefined)return {published:false,reason:reasons.noStore};
  if(!greenReceiptValidV1(receipt)||!usable(receipt))return {published:false,reason:reasons.notGreen};
  if(greenReceiptsV1(context.storeRoot,receipt.triple).some(row=>row.binary.sha256===receipt.binary.sha256))return {published:false,reason:reasons.alreadyPublished};
  if(!await present(context,receipt,host))return {published:false,reason:reasons.noRecord};
  const directory=directoryOf(context.storeRoot,receipt.triple),name=`${String(receipt.publishedAtMs).padStart(policy.timeDigits,"0")}-${receipt.binary.sha256.slice(0,16)}${policy.receiptSuffix}`,temporary=join(directory,`.${name}.${randomBytes(6).toString("hex")}.tmp`);
  mkdirSync(directory,{recursive:true});
  try{writeFileSync(temporary,JSON.stringify(receipt)+"\n",{flag:"wx"});renameSync(temporary,join(directory,name));}catch(error){rmSync(temporary,{force:true});throw error;}
  for(const old of readdirSync(directory).filter(entry=>entry.endsWith(policy.receiptSuffix)&&!entry.startsWith(".")).sort().reverse().slice(policy.keepReceipts))rmSync(join(directory,old),{force:true});
  return {published:true};
 }catch(error){return {published:false,reason:String((error as Error)?.message??error).slice(0,200)};}
}

/** 🧾️ The receipt of a finished build: the manifest that travels with the built artifacts, the digests of the binary and the release receipt next to it as they lie on disk, the toolchain the release receipt names, the generation that was installed, the smoke it passed and the publisher. */
export function greenReceiptOfBuildV1(input:Readonly<{manifest:BuiltArtifactsManifestV1;releaseReceipt:Readonly<{toolchainIdentity?:string}>;generation:string;triple:string;publisher:string;nowMs:number;smoke:GreenReceiptV1["smoke"];contracts:GreenReceiptV1["contracts"]}>):GreenReceiptV1|undefined{
 const [binary,release]=[input.manifest.artifacts[0],input.manifest.artifacts[1]];
 if(binary===undefined||release===undefined||input.releaseReceipt.toolchainIdentity===undefined)return undefined;
 const row:GreenReceiptV1={version:1,triple:input.triple,kind:input.manifest.kind as "native-repo",name:input.manifest.name,sourceClosure:input.manifest.sourceClosure,identity:input.manifest.identity,toolchain:input.releaseReceipt.toolchainIdentity,generation:input.generation,binary:{name:binary.path,sha256:binary.sha256,bytes:binary.bytes},release:{name:release.path,sha256:release.sha256,bytes:release.bytes},smoke:input.smoke,contracts:input.contracts,publishedAtMs:input.nowMs,publisher:input.publisher};
 return greenReceiptValidV1(row)?row:undefined;
}
