import {refuseHeldInstallerV1} from "../../../../✋️holds/🟦️.ts";
import {homedir} from "node:os";
import {probeStoreAccessV1,type StoreAccessV1} from "../../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🔌️probe/🟦️.ts";
import {protectedFolderOfV1} from "../../🟨️.mjs";
import {probeConsentBlockedV1,resolveResponsibleBinaryV1} from "../../🚧️blocked/🟨️.mjs";
import {readMachineSigningFingerprintV1,runToolV1} from "../../🔏️identity/🗝️machine/🟨️.mjs";
import identitySchema from "../../🔏️identity/🧬️schema/🔣️.json" with {type:"json"};
import {ensureHostV1,hostPathsV1,isHostExecutableV1,type HostEnsuredV1,type HostStepV1} from "../🟨️.mjs";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 📐️ The policy of the host readiness: the network file systems, the mount table tool, the environment that names the store and the checkout, the deadline of the store probe.
 * @see ./🧬️schema/🔣️.json */
export const HOST_READINESS_POLICY_V1=schema.definitions.Policy.const;
const P=HOST_READINESS_POLICY_V1,GRANT=identitySchema.definitions.Policy.const.host.grant,TEXTS=schema.definitions.Texts.const;

export type HostStateNameV1="built"|"present"|"missing"|"grant-pending"|"not-applicable";
export type HostEntryV1="documents-folder"|"desktop-folder"|"downloads-folder"|"network-volumes";
export type HostCauseV1="identity"|"compiler"|"compile"|"sign"|"install"|"platform"|"off";
export type HostUnknownV1="not-under-host"|"store-unanswered";
/** 🧾️ The record of one run of the host readiness (`🧬️schema` `Record`): the typed state, the host, the required and pending Files & Folders entries and the text in English and German. */
export type HostRecordV1=Readonly<{version:1;state:HostStateNameV1;app?:string;executable?:string;identity?:string;cause?:HostCauseV1;reason?:string;required?:readonly HostEntryV1[];grant?:"given"|"pending"|"unknown";pending?:readonly HostEntryV1[];unknown?:HostUnknownV1;en:string;de:string}>;
/** 🧮️ Everything the decision needs, already observed: the platform, what `ensureHostV1` answered, the protected folder of the checkout, whether this process is judged against the host, what the consent probe of the checkout and the store probe answered. */
export type HostDecisionInputV1=Readonly<{platform:string;ensured:HostEnsuredV1;home:string;folder?:string;underHost:boolean;documents?:"ok"|"unprotected"|"denied"|"waiting";network:boolean;store?:StoreAccessV1|"unknown";identity?:string}>;
type Language="en"|"de";

const fill=(text:string,fields:Readonly<Record<string,string|undefined>>):string=>text.replace(/\{(\w+)\}/gu,(_all,name:string)=>fields[name]??"");
const listed=(entries:readonly HostEntryV1[],language:Language):string=>{const names=entries.map(entry=>TEXTS[language].entries[entry]);return names.length<2?names.join(""):`${names.slice(0,-1).join(", ")}${TEXTS[language].and}${names.at(-1)}`;};

/** 🗣️ The progress line of one step in English and German. */
export const hostStepTextV1=(step:HostStepV1,fields:Readonly<{app?:string}>={}):Readonly<{en:string;de:string}>=>({en:fill(TEXTS.en.steps[step],fields),de:fill(TEXTS.de.steps[step],fields)});

/** 🌐️ Whether a path lies on a network volume, read from the mount table that `mount` prints (`<source> on <mount point> (<type>, …)`): the longest mount point that holds the path decides, a type of `networkFilesystems` is a network volume. Pure; the table is the kernel's list (`getmntinfo` without waiting), so asking never blocks on a held volume. */
export function networkVolumeOfV1(path:string,table:string):boolean{
 let best:{point:string;type:string}|undefined;
 for(const line of table.split(/\r?\n/u)){
  const found=/^.+? on (.+) \(([^,)]+)/u.exec(line);
  if(found===null)continue;
  const point=found[1]!,inside=path===point||path.startsWith(point.endsWith("/")?point:`${point}/`);
  if(inside&&(best===undefined||point.length>best.point.length))best={point,type:found[2]!.trim()};
 }
 return best!==undefined&&P.networkFilesystems.includes(best.type);
}

/** 📋️ The Files & Folders entries the host needs: the entry of the protected folder the checkout lies in and Network Volumes when the store is a network volume. */
export const hostRequiredEntriesV1=({folder,network}:Readonly<{folder?:string;network:boolean}>):readonly HostEntryV1[]=>[...folder===undefined?[]:[(GRANT.folders as Record<string,HostEntryV1>)[folder]!],...network?[GRANT.network as HostEntryV1]:[]];

/** ⚖️ Decides the state of the host from what was observed (pure; the vectors of `🧪️tests/🏠️host-readiness` pin it and the Python oracle decides independently): off macOS or switched off `not-applicable`, a failed `ensureHostV1` `missing` with its cause and reason, otherwise `built` or `present`, or `grant-pending` when a probe under the host proved an entry refused or held. The grant is `given` only when every required entry was proved, `unknown` when this process is not judged against the host or the store did not answer. */
export function hostStateV1(input:HostDecisionInputV1):HostRecordV1{
 const paths=hostPathsV1(input.home),record=(state:HostStateNameV1,fields:Omit<HostRecordV1,"version"|"state"|"en"|"de">,text:(language:Language)=>string):HostRecordV1=>Object.freeze({version:1,state,...fields,en:text("en"),de:text("de")});
 if(input.platform!=="darwin"||input.ensured.state==="unsupported"){const cause=input.platform!=="darwin"?"platform":"off";return record("not-applicable",{cause},language=>fill(TEXTS[language].states["not-applicable"],{cause:TEXTS[language].causes[cause]}));}
 if(input.ensured.state==="failed"){const {cause,reason}=input.ensured;return record("missing",{cause,reason},language=>fill(TEXTS[language].states.missing,{cause:TEXTS[language].causes[cause],reason}));}
 const required=hostRequiredEntriesV1({folder:input.folder,network:input.network});
 const refused=(entry:HostEntryV1):boolean=>entry===GRANT.network?input.store==="denied":input.documents==="denied"||input.documents==="waiting";
 const pending=input.underHost?required.filter(refused):[];
 const unknown:HostUnknownV1|undefined=required.length===0?undefined:!input.underHost?"not-under-host":input.network&&input.store!=="ok"&&pending.length===0?"store-unanswered":undefined;
 const host={app:paths.app,executable:paths.executable,...input.identity===undefined?{}:{identity:input.identity},required};
 const fields={app:paths.app,executable:paths.executable};
 if(pending.length>0)return record("grant-pending",{...host,grant:"pending",pending},language=>fill(TEXTS[language].states["grant-pending"],{...fields,pending:listed(pending,language)}));
 const state=input.ensured.state==="built"?"built":"present",grant=unknown===undefined?"given":"unknown";
 return record(state,{...host,grant,...unknown===undefined?{}:{unknown}},language=>fill(TEXTS[language].states[state],fields)+fill(required.length===0?TEXTS[language].grants.none:unknown===undefined?TEXTS[language].grants.given:TEXTS[language].grants.unknown[unknown],{...fields,required:listed(required,language)}));
}

/** 🚦️ The readiness entry of the fleet host, shared by the readiness stage `fleet-host` and provisioning: `ensureHostV1` makes the host (announcing each step through `progress`), then, only when this process runs under the host, the checkout is probed by the consent door (a bounded child, `waiting` instead of a hang) and the store by the store gate's probe thread (a listing that does not return answers `slow` at the deadline, which proves no refusal): nothing here ever waits on a held open. `run`, `responsible`, `documents`, `mounts` and `storeAccess` replace the system in tests.
 * @see ../🟨️.mjs `ensureHostV1`
 * @see ../../🚧️blocked/🟨️.mjs `probeConsentBlockedV1`
 * @see ../../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🔌️probe/🟦️.ts `probeStoreAccessV1` */
export async function hostReadinessV1({home=homedir(),platform=process.platform,environment=process.env,run=runToolV1,root=environment[P.rootEnvironment]??process.cwd(),progress=()=>{},responsible=()=>resolveResponsibleBinaryV1({platform,home,environment}),documents=checkout=>probeConsentBlockedV1(checkout,{platform,home,environment}),mounts=()=>run(P.mountTool,[]).output,storeAccess=store=>probeStoreAccessV1(store,P.storeDeadlineMilliseconds)}:Readonly<{home?:string;platform?:string;environment?:Record<string,string|undefined>;run?:(file:string,args:string[])=>{status:number;output:string};root?:string;progress?:(step:HostStepV1,fields:Readonly<{app?:string}>)=>void;responsible?:()=>Promise<string|undefined>;documents?:(root:string)=>Promise<{state:"ok"|"unprotected"|"denied"|"waiting"}>;mounts?:()=>string;storeAccess?:(store:string)=>Promise<StoreAccessV1>}>={}):Promise<HostRecordV1>{
 if(run===runToolV1)refuseHeldInstallerV1("fleet-host",environment);
 const ensured=await ensureHostV1({home,platform,environment,run,progress}),base={platform,ensured,home,underHost:false,network:false};
 if(ensured.state!=="built"&&ensured.state!=="unchanged")return hostStateV1(base);
 progress("grant",{});
 const folder=protectedFolderOfV1(root,{platform,home}),store=environment[P.storeEnvironment],network=typeof store==="string"&&store!==""&&networkVolumeOfV1(store,mounts()),underHost=isHostExecutableV1(await responsible());
 const [checked,access]=underHost?await Promise.all([folder===undefined?undefined:documents(root).then(verdict=>verdict.state),network?storeAccess(store!):undefined]):[undefined,undefined];
 return hostStateV1({...base,folder,underHost,network,...checked===undefined?{}:{documents:checked},...access===undefined?{}:{store:access},identity:readMachineSigningFingerprintV1({home,platform})});
}
