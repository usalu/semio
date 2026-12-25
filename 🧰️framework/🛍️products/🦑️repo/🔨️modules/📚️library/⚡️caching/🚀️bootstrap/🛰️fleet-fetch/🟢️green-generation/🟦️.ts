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

/** 🎛️ The selection, healing, compatibility and refusal policy of one install source. */
export function greenInstallSourcePolicyV1(source:string):Readonly<{select:boolean;heal:boolean;waive:boolean;refuse:boolean;replay:boolean}>{
 return {select:source===policy.sourceGreen||source===policy.sourceGreenOnly||source===policy.sourceAdopt||source===policy.sourceHeal,heal:source===policy.sourceGreen||source===policy.sourceAdopt,waive:source===policy.sourceAdopt,refuse:source===policy.sourceAdopt||source===policy.sourceGreenOnly,replay:source!==policy.sourceGreenOnly};
}

/** 🚦️ Dispatches selection and optional healing before the authorized build fallback. */
export async function runGreenInstallSourceV1<A extends Readonly<{state:string}>>(source:string,ports:Readonly<{adopt:()=>Promise<A>;heal:(adoption:A)=>Promise<A>;accept:(adoption:A)=>boolean|Promise<boolean>;build:()=>Promise<void>}>):Promise<void>{
 const policy=greenInstallSourcePolicyV1(source);
 if(policy.select){let adoption=await ports.adopt();if(adoption.state==="build"&&policy.heal)adoption=await ports.heal(adoption);if(await ports.accept(adoption))return;}
 await ports.build();
}

/** 🧾️ What a successful install binds: the source cut, the host class, the toolchain, the generation, the digests of the payload, the smoke it passed and who published when. */
export type GreenArtifactV1=Readonly<{name:string;sha256:string;bytes:number}>;
export type GreenReceiptV1=Readonly<{version:1;triple:string;kind:"native-repo";name:string;sourceClosure:string;identity:string;toolchain:string;generation:string;binary:GreenArtifactV1;release:GreenArtifactV1;dispatcher?:GreenArtifactV1;smoke:Readonly<{help:boolean;toolDispatch:boolean}>;contracts:Readonly<Record<string,string>>;publishedAtMs:number;publisher:string;signature:Readonly<{origin:string;value:string}>}>;

/** 🧾️ A receipt before it is signed: everything the signature covers. */
export type GreenReceiptBodyV1=Omit<GreenReceiptV1,"signature">;
/** 🎯️ What a consumer needs: a source cut it prefers when one is published, the instant before which no generation counts, and the digests of the contract files of its checkout (every one must equal the receipt's or be one of the digests `accepts` lists for its path, the contracts of older generations that the binary still reads as proven by {@link greenAcceptedDigestsV1}, so only generations that the checkout does not refuse with `[stale-binary-contract]` count). */
export type GreenNeedV1=Readonly<{sourceClosure?:string;notBeforeMs?:number;contracts?:Readonly<Record<string,string>>;accepts?:Readonly<Record<string,readonly string[]>>}>;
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
/** 📦️ The ordered files authenticated by one green payload. */
export const greenPayloadArtifactsV1=(row:Pick<GreenReceiptV1,"binary"|"release"|"dispatcher">):readonly GreenArtifactV1[]=>Object.freeze([row.binary,row.release,...row.dispatcher?[row.dispatcher]:[]]);
/** 🔑️ The identity of the complete payload, including the release and dispatcher. */
export const greenPayloadIdentityV1=(row:Pick<GreenReceiptV1,"binary"|"release"|"dispatcher">):string=>createHash("sha256").update(JSON.stringify(greenPayloadArtifactsV1(row).map(file=>[file.name,file.sha256,file.bytes]))).digest("hex");

/** 🧮️ The one rule of selection (a receipt counts only when its signature value is in `verified`, the set the caller proved against the fleet registry with `greenVerifiedV1`): of the receipts of this host class, only those that passed their smoke, are not older than the maximum age and not older than the floor, and (when the checkout's contract digests are given) were built against exactly those contract files count. With `installedStale` (the installed binary was refused for the checkout's contract) the installed binary and every receipt not newer than the installed one's own are dropped, so the installed generation is never `current` and a reinstall never loops on it. A receipt of the needed source cut comes first, then the newest first (ties by binary digest); a binary twice is listed once. The installed binary being the first one means `current`, and so does an installed generation that this machine adopted from that very receipt and re-signed (`installedAdoption`: the server frontend and the server release receipt its own receipt names), so a second install neither restores nor signs again; for the stale rule such an installation counts as the server binary it adopted; no receipt left means `build` with the first reason that emptied the list. A pure function.
 * @see ./🧪️tests/🔣️.json @see ./🧪️tests/🐍️.py */
export function greenSelectV1(input:Readonly<{receipts:readonly GreenReceiptV1[];verified:ReadonlySet<string>;triple:string;installedBinary?:string;installedRelease?:string;installedAdoption?:GreenAdoptionMarkV1;installedStale?:boolean;need?:GreenNeedV1;nowMs:number;waive?:readonly GreenPredicateV1[]}>):GreenDecisionV1{
 const need=input.need??{},stages=greenStagesV1(input);
 let rows=[...input.receipts];
 for(const [reason,keep] of stages){
  rows=rows.filter(keep);
  if(rows.length!==0)continue;
  if(reason==="incompatible"){
   const eligible=stages.filter(([stage])=>stage!=="badSignature");
   if(input.receipts.some(row=>eligible.every(([,accept])=>accept(row))))return {action:"build",order:[],reason:"badSignature"};
  }
  return {action:"build",order:[],reason};
 }
 rows.sort((left,right)=>Number(need.sourceClosure!==undefined&&right.sourceClosure===need.sourceClosure)-Number(need.sourceClosure!==undefined&&left.sourceClosure===need.sourceClosure)||newest(left,right));
 const order=[...new Set(rows.map(greenPayloadIdentityV1))];
 const top=rows[0]!,adopted=input.installedAdoption!==undefined&&input.installedAdoption.binary===top.binary.sha256&&input.installedAdoption.release===top.release.sha256;
 return {action:adopted||input.installedBinary===top.binary.sha256&&(input.installedRelease===undefined||input.installedRelease===top.release.sha256)?"current":"adopt",order};
}

/** 🛂️ What an installed generation re-signed by this machine stands for: the sha256 of the server-built frontend and of the server's release receipt that its own release receipt names (`adopted` of the release receipt schema). */
export type GreenAdoptionMarkV1=Readonly<{binary:string;release:string}>;

/** 🚫️ The predicates a green candidate must pass, as the schema names them. */
export type GreenPredicateV1=keyof typeof schema.definitions.Predicates.const;
/** 🚫️ The names of the predicates of the selection, authored in the schema (`Predicates`). @see ./🧬️schema/🔣️.json */
export const GREEN_PREDICATES_V1:readonly GreenPredicateV1[]=schema.definitions.PredicateOrder.const.filter((name):name is GreenPredicateV1=>Object.hasOwn(schema.definitions.Predicates.const,name));

const greenStagesV1=(input:Readonly<{receipts:readonly GreenReceiptV1[];verified:ReadonlySet<string>;triple:string;installedBinary?:string;installedAdoption?:GreenAdoptionMarkV1;installedStale?:boolean;need?:GreenNeedV1;nowMs:number;waive?:readonly GreenPredicateV1[]}>):readonly (readonly [GreenPredicateV1,(row:GreenReceiptV1)=>boolean])[]=>{
 const installed=input.installedAdoption?.binary??input.installedBinary;
 const need=input.need??{},floor=need.notBeforeMs??0,installedAt=input.installedStale===true&&installed!==undefined?Math.max(0,...input.receipts.filter(row=>row.triple===input.triple&&row.binary.sha256===installed&&greenReceiptVerifiedV1(row,input.verified)).map(row=>row.publishedAtMs)):0;
 const stages:readonly (readonly [GreenPredicateV1,(row:GreenReceiptV1)=>boolean])[]=[["none",row=>row.triple===input.triple],["notGreen",usable],["badSignature",row=>greenReceiptVerifiedV1(row,input.verified)],["tooOld",row=>input.nowMs-row.publishedAtMs<=policy.maximumAgeMilliseconds],["notAfter",row=>row.publishedAtMs>=floor],["incompatible",row=>need.contracts===undefined||Object.entries(need.contracts).every(([path,digest])=>row.contracts[path]===digest||input.waive?.includes("incompatible")!==true&&need.accepts?.[path]?.includes(row.contracts[path]!)===true)],["noNewer",row=>input.installedStale!==true||(row.binary.sha256!==installed&&row.publishedAtMs>installedAt)]];
 return stages.map(([name,keep])=>[name,name!=="incompatible"&&input.waive?.includes(name)===true?()=>true:keep] as const);
};

/** 🧾️ Why one green candidate was left out: the first predicate it failed (`predicate`, its text is `Predicates` of the schema) and, for `incompatible`, the contract files whose digest differs from the checkout's. */
export type GreenExclusionV1=Readonly<{generation:string;binary:string;publishedAtMs:number;publisher:string;predicate:GreenPredicateV1;paths:readonly string[]}>;

/** 🚫️ The typed reason every receipt of the store is excluded from the selection, newest first, in the order of the predicates of {@link greenSelectV1}; a receipt that passes every predicate has no row. A pure function with the same input as the selection.
 * @see ./🧪️tests/🚫️exclusions/🟦️.ts */
export function greenExclusionsV1(input:Parameters<typeof greenSelectV1>[0]):readonly GreenExclusionV1[]{
 const stages=greenStagesV1(input),contracts=input.need?.contracts,rows:GreenExclusionV1[]=[];
 for(const row of [...input.receipts].sort(newest)){
  const failed=stages.find(([,keep])=>!keep(row));
  if(failed===undefined)continue;
  const paths=failed[0]==="incompatible"&&contracts!==undefined?Object.entries(contracts).filter(([path,digest])=>row.contracts[path]!==digest&&(input.waive?.includes("incompatible")===true||input.need?.accepts?.[path]?.includes(row.contracts[path]!)!==true)).map(([path])=>path).sort():[];
  rows.push({generation:row.generation,binary:row.binary.sha256,publishedAtMs:row.publishedAtMs,publisher:row.publisher,predicate:failed[0],paths});
 }
 return Object.freeze(rows);
}

/** 🗣️ The bilingual line that names one exclusion: the generation, its publisher and the predicate with its text (and the differing contract files, as `<n> file(s)`). */
export function greenExclusionTextV1(row:GreenExclusionV1,environment:Readonly<Record<string,string|undefined>>=process.env):string{
 const predicate=schema.definitions.Predicates.const[row.predicate],say=(language:"en"|"de")=>greenTextV1("excluded",{generation:row.generation.slice(0,12),publisher:row.publisher,predicate:row.predicate,paths:String(row.paths.length),reason:predicate[language]},{SEMIO_LANGUAGE:language}),language=environment.SEMIO_LANGUAGE;
 return language==="en"||language==="de"?say(language):say("en")+" / "+say("de");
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
 const inputs=builtArtifactsInputsV1(receipt),parts=setupKeyPartsV1(`${BUILT_ARTIFACTS_POLICY_V1.taskPrefix}:${receipt.kind}:${receipt.name}`,inputs,"host",[...greenPayloadArtifactsV1(receipt).map(row=>row.name),BUILT_ARTIFACTS_POLICY_V1.manifestName],klass);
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
 if(binary===undefined||release===undefined||input.releaseReceipt.toolchainIdentity===undefined||input.manifest.artifacts.length!==(expected?3:2)||expected&&(dispatcher===undefined||dispatcher.path!==expected.name||dispatcher.sha256!==expected.sha256||dispatcher.bytes!==expected.bytes)||new Set(input.manifest.artifacts.map(row=>row.path)).size!==input.manifest.artifacts.length)return undefined;
 const row:GreenReceiptBodyV1={version:1,triple:input.triple,kind:input.manifest.kind as "native-repo",name:input.manifest.name,sourceClosure:input.manifest.sourceClosure,identity:input.manifest.identity,toolchain:input.releaseReceipt.toolchainIdentity,generation:input.generation,binary:{name:binary.path,sha256:binary.sha256,bytes:binary.bytes},release:{name:release.path,sha256:release.sha256,bytes:release.bytes},...expected?{dispatcher:{...expected}}:{},smoke:input.smoke,contracts:input.contracts,publishedAtMs:input.nowMs,publisher:input.publisher};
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

/** 🔍️ The signature values of the receipts that verify: `verify(origin,text,signature)` is the registry check of the fleet (`verifyFleetDocumentV1` with the role and label of the policy), asked once per receipt and never throwing. */
const verifiedReceiptsV1=new WeakMap<ReadonlySet<string>,ReadonlySet<string>>();
/** 🛡️ Requires the original issued verification set and the exact signed receipt. */
export function greenReceiptVerifiedV1(receipt:GreenReceiptV1,verified:ReadonlySet<string>):boolean{return greenReceiptValidV1(receipt)&&receipt.publisher===receipt.signature.origin&&verifiedReceiptsV1.get(verified)?.has(canonical(receipt))===true;}
export async function greenVerifiedV1(verify:(origin:string,text:string,signature:string)=>Promise<boolean>,receipts:readonly GreenReceiptV1[]):Promise<ReadonlySet<string>>{
 const out=new Set<string>();
 const exact=new Set<string>();
 for(const row of receipts){
  const {signature,...body}=row;
  try{const before=canonical(row),text=greenReceiptTextV1(body),origin=signature.origin,value=signature.value;if(greenReceiptValidV1(row)&&row.publisher===origin&&await verify(origin,text,value)&&canonical(row)===before){out.add(value);exact.add(before);}}catch{}
 }
 verifiedReceiptsV1.set(out,exact);
 return out;
}
