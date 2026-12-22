import {statSync} from "node:fs";
import {homedir} from "node:os";
import {join} from "node:path";
import reinstall from "../../../../⌨️command/🛂️admission/🧬️schema/🔁️reinstall.json" with {type:"json"};
import door from "../../../../🚪️door/🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export const READY_FIT_POLICY_V1=schema.definitions.Policy.const;
const texts=schema.definitions.Texts.const,policy=READY_FIT_POLICY_V1;
type Contracts=Readonly<Record<string,string>>;
export type ReadyFitReleaseV1=Readonly<{binary:string;publisher:string;verified:boolean;smoke:boolean;withdrawn:boolean;publishedAtMs:number;contracts:Contracts}>;
export type ReadyFitInputV1=Readonly<{installed:Readonly<{binary:string;contracts:Contracts|null}>|null;live:Contracts;accepts:Readonly<Record<string,readonly string[]>>;server:string;releases:readonly ReadyFitReleaseV1[];nowMs:number;attempts:number}>;
export type ReadyFitVerdictV1=Readonly<{verdict:"fits"|"adopt"|"wait"|"first-install";release:string|null;differs:readonly string[]}>;

/** 🧲️ The paths of the live contract files that `contracts` neither equals nor the binary is known to read; every path without a record. A pure function. */
export function readyFitDiffersV1(input:Pick<ReadyFitInputV1,"live"|"accepts">,contracts:Contracts|null):readonly string[]{
 return Object.keys(input.live).filter(path=>contracts===null||contracts[path]!==input.live[path]&&!input.accepts[path]?.includes(contracts[path]??"")).sort();
}

/** ⚖️ The whole fit decision of one worker: without a command the first install, a fitting command stays, else the newest verified, smoke-passed, not withdrawn and young enough release of the group server that fits, unless its adoption already failed too often; else waiting. A pure function.
 * @see ./🧪️tests/🔣️.json @see ./🧪️tests/🐍️.py */
export function readyFitV1(input:ReadyFitInputV1):ReadyFitVerdictV1{
 if(input.installed===null)return{verdict:"first-install",release:null,differs:[]};
 const differs=readyFitDiffersV1(input,input.installed.contracts);
 if(differs.length===0)return{verdict:"fits",release:null,differs};
 const release=input.releases.filter(row=>row.publisher===input.server&&row.verified&&row.smoke&&!row.withdrawn&&input.nowMs-row.publishedAtMs<=policy.maximumReleaseAgeMilliseconds&&readyFitDiffersV1(input,row.contracts).length===0)
  .sort((left,right)=>right.publishedAtMs-left.publishedAtMs||(left.binary<right.binary?-1:left.binary>right.binary?1:0))[0];
 return release!==undefined&&input.attempts<policy.maximumAdoptionAttempts?{verdict:"adopt",release:release.binary,differs}:{verdict:"wait",release:null,differs};
}

/** 🚰️ What an install of `source` does on this machine: an automatic install of a worker that has a command never compiles (`green` and `heal` become the refusing source) and never fails for a release it cannot adopt (`holds`); it keeps the command when it fits or nothing fits (`keeps`). An explicit install, the server and a worker without a command are untouched. A pure function. */
export function readyFitInstallRuleV1(input:Readonly<{source:string;worker:boolean;verdict:ReadyFitVerdictV1["verdict"]|null}>):Readonly<{source:string;keeps:boolean;holds:boolean}>{
 if(!input.worker||input.verdict===null||input.verdict==="first-install"||!policy.automaticSources.includes(input.source))return{source:input.source,keeps:false,holds:false};
 return{source:policy.downgradedSources.includes(input.source)?policy.refusingSource:input.source,keeps:input.verdict==="fits"||input.verdict==="wait",holds:true};
}

/** 🕊️ Whether a failed stage of a worker with a command ends in waiting for a release instead of a recorded failure with its back-off: any failure of the installing stage while it adopts, a stale-launcher refusal, a refused unknown verb. A pure function. */
export function readyFitFailureV1(input:Readonly<{holds:boolean;verdict:ReadyFitVerdictV1["verdict"]|null;installing:boolean;stale:boolean;unknownVerb:string|null}>):"wait"|"record"{
 return input.holds&&(input.installing&&input.verdict==="adopt"||input.stale||input.unknownVerb!==null)?"wait":"record";
}

/** 🌫️ Whether this process is the background self-reinstall of a stale `repo` (its hand-off count at the maximum and the heal source), whose install publishes no CLI release; an explicit install and the heal run of readiness carry no hand-off count. A pure function.
 * @see ../../../../⌨️command/🛂️admission/🧬️schema/🔁️reinstall.json */
export function readyFitBackgroundInstallV1(environment:Readonly<Record<string,string|undefined>>):boolean{
 return environment[reinstall.attempted]===String(reinstall.maximumHandoffs)&&environment[reinstall.installSource]===reinstall.installSourceHeal;
}

/** 🌿️ Whether the release output holds something this install has to activate: other bytes than the installed frontend, written after the installed generation was activated. A pure function. */
export function readyFitFreshV1(input:Readonly<{output:Readonly<{binary:string;changedMs:number}>|null;installed:Readonly<{binary:string;activatedMs:number}>}>):boolean{
 return input.output!==null&&input.output.binary!==input.installed.binary&&input.output.changedMs>input.installed.activatedMs;
}

/** 🔎️ {@link readyFitFreshV1} of the release output of `root` against the generation installed under `home`. */
export async function readyFitOutputFreshV1(input:Readonly<{root:string;home?:string;environment?:Readonly<Record<string,string|undefined>>}>):Promise<boolean>{
 const[green,cli,{nativeRepoLayoutV1},{default:generation},{createHash},{readFileSync}]=await Promise.all([import("../../../../../../💻️client/🔌️mcp/🔨️build/🟢️green/🟦️.ts"),import("../../../../../📦️packages/🟦️typescript/🚨️policy/🖥️cli/🟦️.ts"),import("../../../../../../💻️client/🔌️mcp/📥️installation/✅️verification/🟨️.mjs"),import("../../../../../../💻️client/🔌️mcp/📥️installation/🧬️schema/🧬️generation.json",{with:{type:"json"}}),import("node:crypto"),import("node:fs")]);
 const home=input.home??homedir(),environment=input.environment??process.env,installed=green.greenInstalledV1(home,environment);
 if(installed===undefined)return true;
 try{
  const binary=cli.canonicalMcpBinV1(input.root,"release"),row=statSync(binary),pointer=statSync(join(nativeRepoLayoutV1(process.platform,home,environment.LOCALAPPDATA??"").root,generation.$defs.Protocol.const.pointer));
  return readyFitFreshV1({output:{binary:createHash("sha256").update(readFileSync(binary)).digest("hex"),changedMs:Math.max(row.mtimeMs,row.ctimeMs)},installed:{binary:installed.binary,activatedMs:pointer.mtimeMs}});
 }catch{return false;}
}

const literal=(text:string):string=>text.replace(/[.*+?^${}()|[\]\\]/gu,"\\$&");
const refusal=(template:string):RegExp=>{const seen=new Set<string>();return new RegExp(literal(template).replace(/\\\{(command|subcommand)\\\}/gu,(_,name:string)=>seen.has(name)?`\\k<${name}>`:(seen.add(name),`(?<${name}>[^"\\s]+)`)).replace(/\\\{known\\\}/gu,".*?"),"u");};
const refusals=(["unknownCommand","unknownSubcommand"] as const).flatMap(key=>(["en","de"] as const).map(language=>refusal(door.texts[key][language])));

/** 🔭️ The native verb (with its subcommand) that the installed command refused as unknown in the output of a run, `null` when it refused none. A pure function.
 * @see ../../../../🚪️door/🔣️.json `texts` */
export function readyFitUnknownVerbV1(lines:readonly string[]):string|null{
 for(const line of lines)for(const pattern of refusals){const found=pattern.exec(line)?.groups;if(found)return[found.command,found.subcommand].filter(Boolean).join(" ");}
 return null;
}

/** 🗣️ One line of the fit texts in the language of the environment, in both when none is set. */
export function readyFitTextV1(key:keyof typeof texts.en,values:Readonly<Record<string,string>>,environment:Readonly<Record<string,string|undefined>>=process.env):string{
 const fill=(language:"en"|"de")=>texts[language][key].replace(/\{(\w+)\}/gu,(_,name:string)=>values[name]??"?"),asked=environment.SEMIO_LANGUAGE;
 return asked==="en"||asked==="de"?fill(asked):`${fill("en")} / ${fill("de")}`;
}

export type ReadyFitObservationV1=ReadyFitVerdictV1&Readonly<{installed:string|null}>;

/** 👁️ The fit of this machine now: `undefined` for the server of a group, a machine outside a fleet and a checkout whose contracts cannot be read. The contracts of the installed command come from the record its own build or adoption wrote for its digest, else from the signed receipt of that digest; the releases are read only when those do not fit.
 * @see ../../../../../../💻️client/🔌️mcp/🔨️build/🟢️green/🟦️.ts `recordedGreenContractsOfV1` */
export async function observeReadyFitV1(input:Readonly<{root:string;environment?:Readonly<Record<string,string|undefined>>;home?:string;storeRoot?:string;attempts?:number;nowMs?:number;verify?:(origin:string,text:string,signature:string)=>Promise<boolean>}>):Promise<ReadyFitObservationV1|undefined>{
 const[{readFleetMachineV1},{nativeReleaseOriginV1,nativeReleaseServerV1}]=await Promise.all([import("../../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts"),import("../../../../../../💻️client/🔌️mcp/📥️installation/🟦️.ts")]);
 const machine=readFleetMachineV1(input.root);
 if(machine===undefined||nativeReleaseOriginV1(machine))return undefined;
 const[green,contractsModule,witness,generation,cli,{fleetFetchContextV1}]=await Promise.all([import("../../../../../../💻️client/🔌️mcp/🔨️build/🟢️green/🟦️.ts"),import("../../../../../⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/📜️contracts/🟦️.ts"),import("../../../../../⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/📜️contracts/🧾️witness/🟦️.ts"),import("../../../../../⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/🟦️.ts"),import("../../../../../📦️packages/🟦️typescript/🚨️policy/🖥️cli/🟦️.ts"),import("../../../../../⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟦️.ts")]);
 const environment=input.environment??process.env,live=contractsModule.greenContractsV1(input.root),triple=generation.greenTripleV1();
 if(live===undefined||triple===undefined)return undefined;
 const installed=green.greenInstalledV1(input.home??homedir(),environment),nowMs=input.nowMs??Date.now(),attempts=input.attempts??0,server=nativeReleaseServerV1(machine);
 const base={live,accepts:{},server,releases:[],nowMs,attempts} as const,seen=(value:ReadyFitVerdictV1):ReadyFitObservationV1=>({...value,installed:installed?.binary??null});
 if(installed===undefined)return seen(readyFitV1({...base,installed:null}));
 const recorded=green.recordedGreenContractsOfV1(cli.canonicalMcpBinV1(input.root,"release"),installed.binary)??null;
 if(recorded!==null&&readyFitDiffersV1(base,recorded).length===0)return seen(readyFitV1({...base,installed:{binary:installed.binary,contracts:recorded}}));
 const storeRoot=input.storeRoot??fleetFetchContextV1(environment,input.root).storeRoot,receipts=generation.greenReceiptsV1(storeRoot,triple);
 const verified=await generation.greenVerifiedV1(input.verify??green.greenRegistryVerifyV1({root:input.root,storeRoot,environment}),receipts);
 let withdrawn=new Set<string>();
 if(storeRoot!==undefined){const{nativeRecordsV1,targetV1}=await import("../../../../../../🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs");withdrawn=new Set((nativeRecordsV1(storeRoot,targetV1()) as readonly{sha256:string;publisher:string;withdrawn:string|null}[]).filter(row=>row.publisher===server&&row.withdrawn).map(row=>row.sha256));}
 const releases=receipts.map(row=>({binary:row.binary.sha256,publisher:row.publisher,verified:generation.greenReceiptVerifiedV1(row,verified),smoke:row.smoke.help&&row.smoke.toolDispatch,withdrawn:withdrawn.has(row.binary.sha256),publishedAtMs:row.publishedAtMs,contracts:row.contracts}));
 const own=installed.adoption?.binary??installed.binary,contracts=recorded??releases.find(row=>row.binary===own&&row.verified)?.contracts??null;
 return seen(readyFitV1({...base,accepts:witness.greenAcceptedDigestsV1({root:input.root,storeRoot,triple,receipts,need:live}),releases,installed:{binary:installed.binary,contracts}}));
}

/** 🚪️ {@link readyFitInstallRuleV1} of this machine for the install source of this process, with the line to say when the command is kept. */
export async function readyFitInstallV1(input:Readonly<{root:string;source:string;environment?:Readonly<Record<string,string|undefined>>}>):Promise<Readonly<{source:string;keeps:boolean;holds:boolean;line:string}>>{
 const seen=policy.automaticSources.includes(input.source)?await observeReadyFitV1(input):undefined;
 const rule=readyFitInstallRuleV1({source:input.source,worker:seen!==undefined,verdict:seen?.verdict??null});
 return{...rule,line:rule.keeps?readyFitTextV1("keep",{verdict:seen!.verdict},input.environment??process.env):""};
}
