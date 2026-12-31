import {createHash} from "node:crypto";
import {copyFile,mkdir,mkdtemp,readFile,rename,rm,writeFile} from "node:fs/promises";
import {dirname,join} from "node:path";
import {verifyNativeReleaseReceiptV1,type NativeReleaseReceiptV1} from "../✅️verification/🟨️.mjs";
import {loadReadyNativeInputsV1,nativeInputsFileV1,readNativeInputsV1,type NativeInputsV1,type ReadyNativeInputsV1} from "../../🔨️build/📦️release/🧾️native-inputs/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import nativeSchema from "../../../../🤝️shared-worktree/🔁️replica/🔄️native/🧬️schema/🔣️.json" with {type:"json"};

const releasePolicy=nativeSchema.definitions.Publication.const.release;

/** 🛬️ The policy and texts of the adoption (`Protocol` of the schema). */
export const NATIVE_ADOPTION_POLICY_V1=schema.definitions.Protocol.const;

/** 🛬️ Why a worker builds instead of adopting (`Reason` of the schema). */
export type NativeAdoptionReasonV1="noStore"|"noReadiness"|"noPromoted"|"withdrawn"|"untrustedPublisher"|"noRelease"|"receiptRefused"|"inputsUnreadable"|"sourceMismatch"|"treeDiffers"|"signing";

/** 🧾️ What the rule needs of one published record (`Candidate` of the schema). */
export type NativeAdoptionCandidateV1=Readonly<{sha256:string;publishedAtMs:number;promoted:boolean;withdrawn:boolean;trusted:boolean;release:boolean;receiptSource:string|null;inputs:Readonly<{source:string;digest:string}>|null;tree:string|null}>;

/** 🧮️ The verdict of the rule: adopt the record `sha256`, or build for `reason`. */
export type NativeAdoptionVerdictV1=Readonly<{action:"adopt";sha256:string;reason:null}|{action:"build";sha256:null;reason:NativeAdoptionReasonV1}>;

/** 🔎️ The reason one eligible record cannot be adopted, `null` when it can: published by the server of the worker's group, release members, a binding receipt, readable inputs of its source cut and the digest of the worker's tree.
 * @see ../../../../🤝️shared-worktree/🔁️replica/🔄️native/README.md */
export function nativeAdoptionRefusalV1(row:NativeAdoptionCandidateV1):NativeAdoptionReasonV1|null{
 if(!row.trusted)return "untrustedPublisher";
 if(!row.release)return "noRelease";
 if(row.receiptSource===null)return "receiptRefused";
 if(row.inputs===null)return "inputsUnreadable";
 if(row.inputs.source!==row.receiptSource)return "sourceMismatch";
 return row.tree===row.inputs.digest?null:"treeDiffers";
}

const newestFirstV1=(left:Readonly<{publishedAtMs:number;sha256:string}>,right:Readonly<{publishedAtMs:number;sha256:string}>)=>right.publishedAtMs-left.publishedAtMs||(left.sha256<right.sha256?-1:left.sha256>right.sha256?1:0);

/** 🧮️ The adoption rule (`Case` of the fixture): of the promoted records that are not withdrawn, newest first, the first that `nativeAdoptionRefusalV1` accepts is adopted; otherwise the worker builds for the reason of the newest one (`noPromoted` without any). `evaluate` completes a record lazily, so the digest of the tree is computed only for the records the rule reaches.
 * @see ./🧪️tests/🔣️.json */
export async function nativeAdoptionVerdictV1<T extends Readonly<{sha256:string;publishedAtMs:number;promoted:boolean;withdrawn:boolean|string|null}>>(records:readonly T[],evaluate:(record:T)=>Promise<NativeAdoptionCandidateV1>):Promise<NativeAdoptionVerdictV1>{
 const eligible=records.filter(row=>row.promoted&&!row.withdrawn).sort(newestFirstV1);
 let first:NativeAdoptionReasonV1|undefined;
 for(const record of eligible){
  const reason=nativeAdoptionRefusalV1(await evaluate(record));
  if(reason===null)return {action:"adopt",sha256:record.sha256,reason:null};
  first??=reason;
 }
 return {action:"build",sha256:null,reason:first??"noPromoted"};
}

/** 🗣️ A text of the adoption in both languages, `{sha}` and `{source}` cut to 12 digits and `{reason}` (a `Reason`) said in the language of the text. */
export function nativeAdoptionTextV1(key:keyof typeof NATIVE_ADOPTION_POLICY_V1.texts,values:Readonly<Record<string,string>>):string{
 const reasons:Readonly<Record<string,Readonly<{en:string;de:string}>>>=NATIVE_ADOPTION_POLICY_V1.reasons;
 return (["en","de"] as const).map(language=>Object.entries(values).reduce((text,[name,value])=>text.replaceAll(`{${name}}`,name==="sha"||name==="source"?value.slice(0,12):name==="reason"?reasons[value]?.[language]??value:value),NATIVE_ADOPTION_POLICY_V1.texts[key][language])).join(" / ");
}

const sha256=(bytes:Uint8Array|string)=>createHash("sha256").update(bytes).digest("hex");

/** 📖️ A published record as the boot program lists it (`nativeRecordsV1`). */
export type NativeAdoptionRecordV1=Readonly<{target:string;sha256:string;bytes:number;publishedAtMs:number;publisher:string;generation?:string|null;promoted:boolean;withdrawn:string|null;directory:string;release?:Readonly<{receipt:string;dispatcher:string|null;inputs:string}>|null}>;

/** 📎️ The release members of a record, read and bound: the receipt (its sha256 the one the record names, `verifyNativeReleaseReceiptV1` binds it to the binary and its bytes), the binary and the dispatcher (their bytes the ones the receipt names) and the native inputs (their sha256 the one the record names, their closed shape); `undefined` members say which part failed. */
export async function readNativeReleaseMembersV1(record:NativeAdoptionRecordV1,platform:string):Promise<Readonly<{receipt?:NativeReleaseReceiptV1;inputs?:NativeInputsV1}>>{
 const release=record.release,names=nativeReleaseNamesV1(platform);
 if(!release)return {};
 const bounded=async(name:string,limit:number)=>{const bytes=await readFile(join(record.directory,name));if(bytes.length>limit)throw Error("member too large");return bytes;};
 let receipt:NativeReleaseReceiptV1|undefined,inputs:NativeInputsV1|undefined;
 try{
  const text=await bounded(names.receipt,releasePolicy.maximumReceiptBytes),binary=await readFile(join(record.directory,names.binary));
  if(sha256(text)!==release.receipt||binary.length!==record.bytes||sha256(binary)!==record.sha256)throw Error("record members differ");
  const facts=verifyNativeReleaseReceiptV1(new TextDecoder("utf-8",{fatal:true}).decode(text),platform,record.sha256,record.bytes);
  if(Boolean(facts.dispatcher)!==(release.dispatcher!==null))throw Error("dispatcher of the receipt differs from the record");
  if(facts.dispatcher){
   const dispatcher=await readFile(join(record.directory,facts.dispatcher.name));
   if(sha256(dispatcher)!==release.dispatcher||sha256(dispatcher)!==facts.dispatcher.sha256||dispatcher.length!==facts.dispatcher.bytes)throw Error("dispatcher differs from its receipt");
  }
  receipt=facts;
 }catch{receipt=undefined;}
 try{
  const bytes=await bounded(names.inputs,releasePolicy.maximumInputsBytes);
  inputs=sha256(bytes)===release.inputs?readNativeInputsV1(new TextDecoder("utf-8",{fatal:true}).decode(bytes)):undefined;
 }catch{inputs=undefined;}
 return {...receipt?{receipt}:{},...inputs?{inputs}:{}};
}

/** 🏷️ The file names of a record directory on `platform` (`Layout` and `Publication.release` of the native schema). */
export function nativeReleaseNamesV1(platform:string):Readonly<{binary:string;dispatcher:string;receipt:string;inputs:string}>{
 const windows=platform==="win32",layout=nativeSchema.definitions.Layout.const;
 return Object.freeze({binary:windows?layout.binaryWindows:layout.binary,dispatcher:windows?releasePolicy.dispatcherWindows:releasePolicy.dispatcher,receipt:releasePolicy.receipt,inputs:releasePolicy.inputs});
}

/** ✍️ The signing of a release pair on this machine: `sign` gives a verified copy the machine identity and returns the facts of the signed bytes (`signedReleaseBinaryV1`), `verify` proves the signed files with the machine pin (`releaseArtifactSigningV1().verify`), `undefined` when this machine cannot verify. */
export type NativeAdoptionSigningV1=Readonly<{
 sign:<F extends Readonly<{binary:Readonly<{name:string;sha256:string;bytes:number}>}>>(source:string,facts:F,directory:string)=>Promise<Readonly<{source:string;facts:F}>>;
 verify:()=>((base:string,names:readonly string[])=>boolean)|undefined;
}>;

/** 🚫️ A refusal of the adoption with its `Reason`. */
export class NativeAdoptionRefusalErrorV1 extends Error{readonly reason:NativeAdoptionReasonV1;constructor(reason:NativeAdoptionReasonV1){super(reason);this.reason=reason;}}

/** ✍️ The worker's own signature of a server release pair (the one step of the native and the green adoption): copies the frontend and the dispatcher the verified `receipt` names out of `directory`, signs each with this machine's identity (`signing.sign`, which refuses a copy without exactly the receipt's bytes), writes the receipt of the signed bytes (naming in `adopted` the green generation, the server frontend and the server receipt it re-signed, when given) and checks it with `verifyNativeReleaseReceiptV1`, places the three files under their names in `<scratch>/placed` and proves the executables with this machine's pin (`signing.verify`). Throws `NativeAdoptionRefusalErrorV1` (`signing` or `receiptRefused`); a foreign signature is never kept.
 * @see ../../../../🤝️shared-worktree/🔁️replica/🔄️native/README.md */
export async function resignReleasePairV1(options:Readonly<{directory:string;receipt:NativeReleaseReceiptV1;scratch:string;platform:string;signing:NativeAdoptionSigningV1;check:()=>void;adopted?:NonNullable<NativeReleaseReceiptV1["adopted"]>}>):Promise<Readonly<{placed:string;files:ReadonlyMap<string,string>;digests:ReadonlyMap<string,string>;published:NativeReleaseReceiptV1}>>{
 const {directory,receipt,scratch,platform,signing,check}=options,names=nativeReleaseNamesV1(platform);
 let stage:NativeAdoptionReasonV1="signing";
 try{
  const copy=async(name:string)=>{const target=join(scratch,"copy-"+name);await copyFile(join(directory,name),target);return target;};
  const frontend=await signing.sign(await copy(receipt.binary.name),receipt,scratch);
  const dispatcher=receipt.dispatcher?await signing.sign(await copy(receipt.dispatcher.name),{binary:receipt.dispatcher},scratch):undefined;
  check();
  stage="receiptRefused";
  const {adopted:_foreign,dispatcher:_server,...facts}=frontend.facts;
  const published:NativeReleaseReceiptV1={...facts,...dispatcher?{dispatcher:dispatcher.facts.binary}:{},...options.adopted===undefined?{}:{adopted:options.adopted}},text=JSON.stringify(published)+"\n";
  verifyNativeReleaseReceiptV1(text,platform,published.binary.sha256,published.binary.bytes);
  const placed=join(scratch,"placed");await mkdir(placed);
  const files=new Map<string,string>(),digests=new Map<string,string>();
  const place=async(name:string,from:string,digest:string)=>{const target=join(placed,name);await copyFile(from,target);files.set(name,target);digests.set(name,digest);};
  await place(published.binary.name,frontend.source,published.binary.sha256);
  if(dispatcher)await place(dispatcher.facts.binary.name,dispatcher.source,dispatcher.facts.binary.sha256);
  await writeFile(join(scratch,names.receipt),text,{flag:"wx"});await place(names.receipt,join(scratch,names.receipt),sha256(text));
  stage="signing";
  const verify=signing.verify();
  if(verify===undefined||!verify(placed,[published.binary.name,...dispatcher?[dispatcher.facts.binary.name]:[]]))throw new NativeAdoptionRefusalErrorV1("signing");
  return Object.freeze({placed,files,digests,published});
 }catch(error){
  check();
  throw error instanceof NativeAdoptionRefusalErrorV1?error:new NativeAdoptionRefusalErrorV1(stage);
 }
}

/** 🔎️ Why the server-built payload of a CLI release may not be adopted by a worker (twin of `GreenCase` of the fixture), `null` when it may: its signed receipt was published by the server of the worker's group and that server did not withdraw the binary. A daemon promotion marker is not needed: the receipt, with its proven signature and passed smoke, is the release. The server's release receipt is checked afterwards.
 * @see ./🧬️schema/🔣️.json `GreenCase` @see ./🧪️tests/🔣️.json `green` */
export function greenAdoptionRefusalV1(input:Readonly<{publisher:string;binary:string;server:string;records:readonly Readonly<{sha256:string;publisher:string;withdrawn:string|boolean|null}>[]}>):NativeAdoptionReasonV1|null{
 if(input.publisher!==input.server)return "untrustedPublisher";
 return input.records.some(row=>row.sha256===input.binary&&row.publisher===input.server&&row.withdrawn)?"withdrawn":null;
}

/** 🛂️ What a green adoption of a fleet worker needs to take a server-built payload: the server of its group, the native records of its target and the signing of this machine; `undefined` for the server itself, a machine outside a fleet or without a store (they never adopt foreign bytes). */
export async function greenAdoptionTrustV1(workspace:string,check:()=>void,environment:NodeJS.ProcessEnv=process.env):Promise<GreenAdoptionTrustV1|undefined>{
 const [{nativeReleaseOriginV1,nativeReleaseServerV1},{readFleetMachineV1},{fleetFetchContextV1},{nativeRecordsV1,targetV1},{signedReleaseBinaryV1,releaseArtifactSigningV1}]=await Promise.all([import("../🟦️.ts"),import("../../../../📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts"),import("../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟦️.ts"),import("../../../../🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs"),import("../../🔨️build/📦️release/🔏️signed/🟦️.ts")]);
 const machine=readFleetMachineV1(workspace),store=fleetFetchContextV1(environment,workspace).storeRoot;
 if(machine===undefined||nativeReleaseOriginV1(machine)||store===undefined)return undefined;
 return Object.freeze({server:nativeReleaseServerV1(machine),records:nativeRecordsV1(store,targetV1()),platform:process.platform,
  signing:{sign:(source,facts,directory)=>signedReleaseBinaryV1(source,facts,directory,{check,environment}),verify:()=>{const selected=releaseArtifactSigningV1({check,environment});return selected===undefined?undefined:selected.verify??(()=>true);}}});
}

/** 🛂️ The trust a green adoption applies to server-built bytes (`greenAdoptionTrustV1`). */
export type GreenAdoptionTrustV1=Readonly<{server:string;records:readonly Readonly<{sha256:string;publisher:string;promoted:boolean;withdrawn:string|null}>[];platform:string;signing:NativeAdoptionSigningV1}>;

/** 🛬️ Adopts the promoted native release of the group server `server` that matches the tree `root` into the release output `destination`, by the rule of `nativeAdoptionVerdictV1` (a record of any other publisher is refused before any of its files is read): the members of the chosen record are checked (`readNativeReleaseMembersV1`), both executables are signed by this machine (`signing.sign`) and proven by its pin (`signing.verify`), the receipt of the signed bytes is checked like a built one, and `publish` places binary, receipt and dispatcher where the build places them; the native inputs are recorded for the signed binary beside the output (`nativeInputsFileV1`), as a build records them. Resolves the verdict; a failure after the choice is the verdict `build` for `signing` or `receiptRefused`, never a half-written output (the publication is one verified step). */
export async function adoptPromotedNativeReleaseV1(options:Readonly<{
 records:readonly NativeAdoptionRecordV1[];server:string;root:string;destination:string;scratch:string;platform?:string;ready?:ReadyNativeInputsV1|null;
 signing:NativeAdoptionSigningV1;publish:(files:ReadonlyMap<string,string>,digests:ReadonlyMap<string,string>)=>Promise<void>;check?:()=>void;
}>):Promise<NativeAdoptionVerdictV1&Readonly<{source?:string}>>{
 const platform=options.platform??process.platform,check=options.check??(()=>{}),ready=options.ready===undefined?await loadReadyNativeInputsV1():options.ready;
 if(!ready)return {action:"build",sha256:null,reason:"noReadiness"};
 const members=new Map<string,Awaited<ReturnType<typeof readNativeReleaseMembersV1>>>();
 const verdict=await nativeAdoptionVerdictV1(options.records,async record=>{
  check();
  const trusted=record.publisher===options.server;
  if(!trusted)return {sha256:record.sha256,publishedAtMs:record.publishedAtMs,promoted:record.promoted,withdrawn:record.withdrawn!==null,trusted,release:Boolean(record.release),receiptSource:null,inputs:null,tree:null};
  const read=await readNativeReleaseMembersV1(record,platform);members.set(record.sha256,read);
  const tree=read.receipt&&read.inputs&&read.inputs.source===read.receipt.source?ready.digest(options.root,read.inputs.inputs):null;
  return {sha256:record.sha256,publishedAtMs:record.publishedAtMs,promoted:record.promoted,withdrawn:record.withdrawn!==null,trusted,release:Boolean(record.release),receiptSource:read.receipt?.source??null,inputs:read.inputs?{source:read.inputs.source,digest:read.inputs.digest}:null,tree};
 });
 if(verdict.action==="build")return verdict;
 const record=options.records.find(row=>row.sha256===verdict.sha256)!,{receipt,inputs}=members.get(verdict.sha256)!,names=nativeReleaseNamesV1(platform);
 await mkdir(options.scratch,{recursive:true});
 const scratch=await mkdtemp(join(options.scratch,NATIVE_ADOPTION_POLICY_V1.scratchPrefix));
 let failure:NativeAdoptionReasonV1="signing";
 try{
  const adopted=typeof record.generation==="string"&&record.release?{generation:record.generation,binary:record.sha256,release:record.release.receipt}:undefined;
  const signed=await resignReleasePairV1({directory:record.directory,receipt:receipt!,scratch,platform,signing:options.signing,check,...adopted===undefined?{}:{adopted}});
  failure="receiptRefused";
  check();
  await options.publish(signed.files,signed.digests);
  const recorded=nativeInputsFileV1(join(options.destination,names.binary),signed.published.binary.sha256),part=`${recorded}.${process.pid}.tmp`;
  await mkdir(dirname(recorded),{recursive:true});await writeFile(part,JSON.stringify(inputs)+"\n");await rename(part,recorded);
  return {...verdict,source:receipt!.source};
 }catch(error){
  check();
  return {action:"build",sha256:null,reason:error instanceof NativeAdoptionRefusalErrorV1?error.reason:failure};
 }finally{await rm(scratch,{recursive:true,force:true});}
}

/** 🏛️ The adoption a worker of a fleet runs before it would compile the release (`nativeReleaseOriginV1` false): the records of its target in the fleet store that the server of its group published (`nativeReleaseServerV1`), the release output of its build, the machine signing of `🔏️signed`, the artifact publication of the release; says what happened once in both languages, including every reason it compiles. Resolves whether the release was adopted; a machine outside a fleet or the server of its group never adopts (it builds and releases).
 * @see ../../../../🤝️shared-worktree/🔁️replica/🔄️native/README.md
 * @see ../../🔨️build/📦️release/🟦️.ts `buildFrozenRepoReleaseV1` */
export async function adoptPromotedNativeForWorkerV1(options:Readonly<{workspace:string;binary:string;scratch:string;publish:(files:ReadonlyMap<string,string>,digests:ReadonlyMap<string,string>)=>Promise<void>;check:()=>void;say:(line:string)=>void;environment?:NodeJS.ProcessEnv}>):Promise<boolean>{
 const environment=options.environment??process.env;
 const [{nativeReleaseOriginV1,nativeReleaseServerV1},{readFleetMachineV1},{fleetFetchContextV1},{nativeRecordsV1,targetV1},{signedReleaseBinaryV1,releaseArtifactSigningV1}]=await Promise.all([import("../🟦️.ts"),import("../../../../📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts"),import("../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟦️.ts"),import("../../../../🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs"),import("../../🔨️build/📦️release/🔏️signed/🟦️.ts")]);
 const machine=readFleetMachineV1(options.workspace),store=fleetFetchContextV1(environment,options.workspace).storeRoot;
 if(machine===undefined||nativeReleaseOriginV1(machine))return false;
 if(store===undefined){options.say(nativeAdoptionTextV1("build",{reason:"noStore"}));return false;}
 const target=targetV1();
 const verdict=await adoptPromotedNativeReleaseV1({
  records:nativeRecordsV1(store,target),server:nativeReleaseServerV1(machine),root:options.workspace,destination:dirname(options.binary),scratch:options.scratch,check:options.check,publish:options.publish,
  signing:{sign:(source,facts,directory)=>signedReleaseBinaryV1(source,facts,directory,{check:options.check,environment}),verify:()=>{const selected=releaseArtifactSigningV1({check:options.check,environment});return selected===undefined?undefined:selected.verify??(()=>true);}},
 });
 options.say(verdict.action==="adopt"?nativeAdoptionTextV1("adopted",{sha:verdict.sha256,target,source:verdict.source??""}):nativeAdoptionTextV1(verdict.reason==="signing"||verdict.reason==="receiptRefused"?"refused":"build",{reason:verdict.reason}));
 return verdict.action==="adopt";
}
