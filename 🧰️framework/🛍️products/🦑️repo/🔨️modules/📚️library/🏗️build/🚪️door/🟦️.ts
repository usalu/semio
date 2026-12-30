import {noticeLanguagesV1} from "../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import {findWorkspaceRoot} from "../../../../../../🔨️modules/🏃️process/🧭️routing/🏠️workspace/🟦️.ts";
import catalogue from "../⚙️operations/🔣️catalog.json" with {type:"json"};
import type {CapacitySettleV1} from "../🌡️host-capacity/⌨️command/🏁️settle/🟦️.ts";
import policy from "./🔣️.json" with {type:"json"};
import {buildOperationArgumentsV1,normalizeBuildOptionsV1} from "../⚙️operations/🔤️options/🟦️.ts";
import {buildHelpForArgumentsV1,resolveBuildCliLanguageV1} from "../⚙️operations/📖️help/🟦️.ts";
import {profileCurrentPhaseV1,profilePhaseV1} from "../⏱️profile/🟨️.mjs";
import {healReplicaAgentV1} from "./🩹️replica-agent/🟦️.ts";
import {writeResultLineV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/📤️output/🟦️.ts";

/** 🛃️ The part of the neutral operations catalogue the front door reads: languages, global options with their allowed values, command and subcommand names. */
export type BuildDoorCatalogueV1=Readonly<{languages:readonly string[];flags:readonly Readonly<{name:string;aliases?:readonly string[];value:string;valueName?:string;operations?:readonly string[]}>[];operations:readonly Readonly<{name:string;requires:string;synopsis?:string;subcommands?:readonly Readonly<{name:string}>[]}>[]}>;

/** 🛅️ Which commands run without the build implementation, which subcommand sets are closed and the refusal texts. */
export type BuildDoorPolicyV1=Readonly<{version:1;liveness:Readonly<{delaysSeconds:readonly number[];repeatSeconds:number;unknownPhase:string;texts:Readonly<Record<"en"|"de",string>>}>;passthrough:readonly string[];aliases:readonly Readonly<{command:string;operation:string;launcherPathOperands:boolean;launcherAnyOf:readonly string[];insert:readonly string[]}>[];fullTargetPrefixes:readonly string[];environment:Readonly<Record<"--tool"|"--workers",string>>;light:readonly Readonly<{operation:string;export:string;call:"root-args-environment"|"args-options";check?:string}>[];closedSubcommands:readonly string[];localNativeQueries:readonly Readonly<{operation:string;subcommand:string}>[];refusedExitCode:number;quiet:readonly Readonly<{command:string;subcommand:string;option:string}>[];texts:Readonly<Record<BuildDoorRefusalIdV1,Readonly<Record<string,string>>>>}>;

/** 🚧️ The refusals the front door can state before any storage, lease or graph exists. */
export type BuildDoorRefusalIdV1="unknownCommand"|"unknownSubcommand"|"invalidValue"|"missingArgument";

/** 🛣️ Where one invocation goes: help, a refusal, a light command that owns its closure, the installed dashboard, or the full implementation. */
export type BuildDoorRouteV1=Readonly<{kind:"full"}>|Readonly<{kind:"help";args:readonly string[]}>|Readonly<{kind:"refused";id:BuildDoorRefusalIdV1;values:Readonly<Record<string,string>>}>|Readonly<{kind:"light";operation:string;args:readonly string[]}>|Readonly<{kind:"dashboard";args:readonly string[]}>;

const nativeDashboardTargetsV1=new Set(["run","daemon","preferences"]);

/** 🎛️ The control-plane targets that only hand the terminal to the installed dashboard. Graph, batch and dependency flags stay on the full implementation. */
export function nativeDashboardDoorV1(operation:readonly string[],prefixes:readonly string[]):boolean{
 if(operation[0]!=="run")return false;
 const target=operation[1],prefix=prefixes.find(item=>target?.startsWith(item));
 if(target===undefined||prefix===undefined||!nativeDashboardTargetsV1.has(target.slice(prefix.length)))return false;
 const boundary=operation.indexOf("--"),options=operation.slice(2,boundary<0?undefined:boundary);
 return !options.some(option=>/^--(?:graph|batch|parallel|exclude-dependencies)(?:=|$)/u.test(option));
}

/** 🗺️ The language every later text uses and the route chosen once. */
export type BuildDoorPlanV1=Readonly<{language:string;route:BuildDoorRouteV1}>;

/** 🔌️ Replaceable sources, so a test can plan against another catalogue, policy or language rule. */
export type BuildDoorSourcesV1=Readonly<{catalogue?:BuildDoorCatalogueV1;policy?:BuildDoorPolicyV1;language?:(args:readonly string[],environment:NodeJS.ProcessEnv)=>string}>;

/** 🛄️ The only place a light command is named by module: each loader is a literal import, so bundlers and the closure laws see it. */
export const buildDoorLightLoadersV1:Readonly<Record<string,()=>Promise<Readonly<Record<string,unknown>>>>>=Object.freeze({
 leases:()=>import("../🔒️leases/⌨️command/🟦️.ts"),
 capacity:()=>import("../🌡️host-capacity/⌨️command/🟦️.ts"),
 fleet:()=>import("../🚢️fleet-status/⌨️command/🟦️.ts"),
 scheduler:()=>import("../🗓️scheduler/⌨️command/🟦️.ts"),
 "test-file":()=>import("../🔬️test-file/⌨️command/🟦️.ts"),
 "test-rust":()=>import("../🦀️test-rust/⌨️command/🟦️.ts"),
 typecheck:()=>import("../🔬️typecheck/⌨️command/🟦️.ts"),
 land:()=>import("../🚉️land/🧊️image/🟦️.ts"),
 stage:()=>import("../🚉️land/🎭️stage-run/⌨️command/🟦️.ts"),
 limits:()=>import("../🚧️limits/⌨️command/🟦️.ts"),
});

const allowedValues=(source:BuildDoorCatalogueV1,option:string):readonly string[]|undefined=>{const name=source.flags.find(flag=>flag.name===option)?.valueName;return name!==undefined&&/^[A-Za-z0-9-]+(\|[A-Za-z0-9-]+)+$/u.test(name)?name.split("|"):undefined;};

/** 🧮️ Names the operation arguments the way the invocation parser does (global selections consumed, the opaque tail kept) without loading it; a value outside the catalogue's enumeration is reported instead. */
export function selectBuildDoorArgumentsV1(args:readonly string[],environment:NodeJS.ProcessEnv,source:BuildDoorCatalogueV1=catalogue as BuildDoorCatalogueV1,rules:BuildDoorPolicyV1=policy as BuildDoorPolicyV1):Readonly<{args:readonly string[]}>|Readonly<{refused:Readonly<{option:string;value:string;allowed:string}>}>{
 if(args[0]==="fleet"&&args[1]==="run")return {args};
 const chosen:Record<"--tool"|"--workers",{value:string|undefined;from:string}>={"--tool":{value:environment[rules.environment["--tool"]],from:rules.environment["--tool"]},"--workers":{value:environment[rules.environment["--workers"]],from:rules.environment["--workers"]}},selected:string[]=[];
 for(let index=0;index<args.length;index++){
  const argument=args[index]!;
  if(argument==="--"){selected.push(...args.slice(index));break;}
  const option=argument==="--tool"||argument.startsWith("--tool=")?"--tool":argument==="--workers"||argument.startsWith("--workers=")?"--workers":undefined;
  if(option!==undefined){chosen[option]={value:argument===option?args[++index]??"":argument.slice(option.length+1),from:option};continue;}
  if(argument==="--graph-policy"){index++;continue;}
  if(argument.startsWith("--graph-policy="))continue;
  selected.push(argument);
 }
 for(const option of ["--tool","--workers"] as const){
  const {value,from}=chosen[option],allowed=allowedValues(source,option);
  if(value!==undefined&&(option==="--tool"||value!=="")&&allowed&&!allowed.includes(value))return {refused:{option:from,value,allowed:allowed.join("|")}};
 }
 return {args:buildOperationArgumentsV1(selected,source)};
}

/** 🆘️ Tells whether the operation arguments ask for help, as the invocation module does for a request before storage. */
export function buildDoorRequestsHelpV1(args:readonly string[]):boolean{
 const boundary=args.indexOf("--"),head=args.slice(0,boundary<0?undefined:boundary);
 return head.length===0||head.some(argument=>argument==="--help"||argument==="-h");
}

/** 🧷️ The required positional a synopsis names right after the command (`run <project:target>`), when the operation arguments hold none before `--`; the front door refuses it before any storage, lease, capacity grant or graph exists. */
export function missingBuildDoorArgumentV1(row:Readonly<{name:string;synopsis?:string}>,operation:readonly string[]):string|undefined{
 const lead=row.synopsis?.slice(row.name.length).trim().split(/\s+/u)[0];
 if(lead===undefined||!lead.startsWith("<"))return undefined;
 const boundary=operation.indexOf("--");
 return operation.slice(1,boundary<0?undefined:boundary).some(argument=>!argument.startsWith("-"))?undefined:lead;
}

/** 🎯️ Chooses the language and the route of one invocation from the catalogue alone; nothing else is loaded, read or spawned. */
export function planBuildDoorV1(typed:readonly string[],environment:NodeJS.ProcessEnv,sources:BuildDoorSourcesV1={}):BuildDoorPlanV1{
 const source=sources.catalogue??(catalogue as BuildDoorCatalogueV1),rules=sources.policy??(policy as BuildDoorPolicyV1),typedArgs=normalizeBuildOptionsV1(typed,source),language=(sources.language??resolveBuildCliLanguageV1)(typedArgs,environment),full={language,route:{kind:"full"} as const};
 if(rules.passthrough.includes(typedArgs[0]??""))return full;
 const selection=selectBuildDoorArgumentsV1(typedArgs.slice(typedArgs[0]==="repo"?1:0),environment,source,rules);
 if("refused" in selection)return {language,route:{kind:"refused",id:"invalidValue",values:selection.refused}};
 const selected=selection.args,alias=rules.aliases.find(row=>row.command===selected[0]);
 const boundary=selected.indexOf("--"),head=boundary<0?selected:selected.slice(0,boundary);
 const operation=alias?[alias.operation,...alias.insert.filter(flag=>!head.includes(flag)),...selected.slice(1)]:selected,command=operation[0];
 if(nativeDashboardDoorV1(operation,rules.fullTargetPrefixes))return {language,route:{kind:"dashboard",args:operation}};
 if(command==="run"&&rules.fullTargetPrefixes.some(prefix=>operation[1]?.startsWith(prefix)))return full;
 if(buildDoorRequestsHelpV1(operation))return {language,route:{kind:"help",args:operation}};
 const row=command===undefined||command.startsWith("-")?undefined:source.operations.find(candidate=>candidate.name===command);
 if(command!==undefined&&!command.startsWith("-")&&!row)return {language,route:{kind:"refused",id:"unknownCommand",values:{command,known:source.operations.map(candidate=>candidate.name).join(", ")}}};
 const subcommand=operation[1];
 if(row&&rules.closedSubcommands.includes(row.name)&&subcommand!==undefined&&!subcommand.startsWith("-")&&!row.subcommands?.some(candidate=>candidate.name===subcommand))return {language,route:{kind:"refused",id:"unknownSubcommand",values:{command:row.name,subcommand,known:(row.subcommands??[]).map(candidate=>candidate.name).join(", ")}}};
 const usage=row?missingBuildDoorArgumentV1(row,operation):undefined;
 if(row&&usage!==undefined)return {language,route:{kind:"refused",id:"missingArgument",values:{command:row.name,usage}}};
 if(row&&rules.light.some(candidate=>candidate.operation===row.name))return {language,route:{kind:"light",operation:row.name,args:operation}};
 return full;
}

/** 🚫️ Renders one refusal in the chosen language from the policy texts; every placeholder is named in the route values. */
export function renderBuildDoorRefusalV1(route:Extract<BuildDoorRouteV1,{kind:"refused"}>,language:string,rules:BuildDoorPolicyV1=policy as BuildDoorPolicyV1):string{
 const text=rules.texts[route.id][language];
 if(text===undefined)throw Error(`No ${route.id} text for ${language}`);
 return text.replace(/\{([A-Za-z]+)\}/gu,(_match,name:string)=>route.values[name]??`{${name}}`);
}

/** 🪛️ What the front door needs from its process: output, exit code and the loader of one light command. */
export type BuildDoorPortsV1=Readonly<{settle?:()=>CapacitySettleV1|Promise<CapacitySettleV1>;claim?:()=>Promise<void>;snapshot?:(operation:readonly string[])=>Promise<number|undefined>;write:(line:string)=>void;error:(line:string)=>void;exit:(code:number)=>void;load:(operation:string)=>Promise<Readonly<Record<string,unknown>>>;dashboard?:(root:string,args:readonly string[],environment:NodeJS.ProcessEnv)=>Promise<number>;restart?:(run:()=>Promise<void>,argv:readonly string[],environment:NodeJS.ProcessEnv,canRestart:()=>boolean)=>Promise<void>}>;

/** 🖥️ The ports of the real process. */
export function buildDoorProcessPortsV1():BuildDoorPortsV1{
 return {settle:async()=>(await import("../🌡️host-capacity/⌨️command/🏁️settle/🟦️.ts")).createCapacitySettleV1(),write:writeResultLineV1,error:line=>console.error(line),exit:code=>{process.exitCode=code;},load:operation=>{const loader=buildDoorLightLoadersV1[operation];if(!loader)throw Error(`No light loader for ${operation}`);return loader();}};
}

/** 🤫️ Tells whether one command line keeps its stderr free of the door's own liveness lines: the queries the policy names under `quiet` (`tools exec --light`) are short, and their output is hashed as an input by the build tool (Nx hashes stdout and stderr of a `runtime` input), so a line that depends on the load, the seconds waited or the language would give every task a hash of its own on every machine and run. */
export function buildDoorStaysQuietV1(typed:readonly string[],environment:NodeJS.ProcessEnv,source:BuildDoorCatalogueV1=catalogue as BuildDoorCatalogueV1,rules:BuildDoorPolicyV1=policy as BuildDoorPolicyV1):boolean{
 const selection=selectBuildDoorArgumentsV1(normalizeBuildOptionsV1(typed,source).slice(typed[0]==="repo"?1:0),environment,source,rules);
 if("refused" in selection)return false;
 const boundary=selection.args.indexOf("--"),head=selection.args.slice(0,boundary<0?undefined:boundary);
 return rules.quiet.some(row=>head[0]===row.command&&head[1]===row.subcommand&&head.includes(row.option));
}

/** 🧭️ The operation words of one command line (global selections consumed, the opaque tail kept), empty when the line is refused; the snapshot hook of the front door reads the command from it. */
export function buildDoorOperationV1(typed:readonly string[],environment:NodeJS.ProcessEnv,source:BuildDoorCatalogueV1=catalogue as BuildDoorCatalogueV1,rules:BuildDoorPolicyV1=policy as BuildDoorPolicyV1):readonly string[]{
 const selection=selectBuildDoorArgumentsV1(normalizeBuildOptionsV1(typed,source).slice(typed[0]==="repo"?1:0),environment,source,rules);
 return "refused" in selection?[]:selection.args;
}

/** 💓️ Says every few seconds what the front door works on until the build script reports itself: the first sentence after 5 s, then after 10 s and 20 s, then every 30 s, in the chosen language or in both when none is chosen; the phase is the one the profile started last. Returns the call that stops it. */
export function startBuildDoorLivenessV1(environment:NodeJS.ProcessEnv,options:Readonly<{write?:(line:string)=>void;phase?:()=>string|undefined;delaysMilliseconds?:readonly number[];repeatMilliseconds?:number;now?:()=>number;policy?:BuildDoorPolicyV1}>={}):()=>void{
 const rules=(options.policy??(policy as BuildDoorPolicyV1)).liveness,write=options.write??(line=>{process.stderr.write(line+"\n");}),phase=options.phase??profileCurrentPhaseV1,now=options.now??(()=>performance.now()),delays=options.delaysMilliseconds??rules.delaysSeconds.map(seconds=>seconds*1000),repeat=options.repeatMilliseconds??rules.repeatSeconds*1000,languages:readonly ("en"|"de")[]=noticeLanguagesV1(["en","de"] as const,environment),started=now();
 let index=0,timer:ReturnType<typeof setTimeout>|undefined,stopped=false;
 const beat=()=>{if(stopped)return;const seconds=String(Math.round((now()-started)/1000)),current=phase()??rules.unknownPhase;for(const language of languages)write(rules.texts[language].replace("{seconds}",()=>seconds).replace("{phase}",()=>current));schedule();};
 const schedule=()=>{if(stopped)return;const wait=index<delays.length?delays[index]!-(index===0?0:delays[index-1]!):repeat;index++;timer=setTimeout(beat,wait);timer.unref();};
 schedule();
 return()=>{stopped=true;if(timer!==undefined)clearTimeout(timer);};
}

/** 🛎️ Serves help, refusals and light commands (a real invocation first starts a replica agent that launchd loaded but does not run, see `🩹️replica-agent`); returns `full` only when the build implementation has to start, so a command that needs none never loads it. */
export async function runBuildDoorV1(root:string,typed:readonly string[],environment:NodeJS.ProcessEnv,ports:BuildDoorPortsV1=buildDoorProcessPortsV1(),sources:BuildDoorSourcesV1={}):Promise<"handled"|"full">{
 const rules=sources.policy??(policy as BuildDoorPolicyV1);
 if(environment===process.env)try{healReplicaAgentV1();}catch{}
 let plan:BuildDoorPlanV1;
 try{plan=await profilePhaseV1("door.plan",()=>planBuildDoorV1(typed,environment,sources));}catch(error){ports.error(error instanceof Error?error.message:String(error));ports.exit(rules.refusedExitCode);return "handled";}
 if(environment===process.env)process.env.SEMIO_LANGUAGE=plan.language;
 const route=plan.route,localized={...environment,SEMIO_LANGUAGE:plan.language};
 if(route.kind==="help"){ports.write(buildHelpForArgumentsV1(route.args,localized));return "handled";}
 if(route.kind==="refused"){ports.error(renderBuildDoorRefusalV1(route,plan.language,rules));ports.exit(rules.refusedExitCode);return "handled";}
 if(route.kind==="full")await ports.claim?.();
 const checked=route.kind==="light"?rules.light.find(candidate=>candidate.operation===route.operation)?.check:undefined;
 if(route.kind==="light"&&checked!==undefined){
  const refusal=(await ports.load(route.operation))[checked] as (args:readonly string[],language:string)=>string|undefined,text=refusal(route.args.slice(1),plan.language);
  if(text!==undefined){ports.error(text);ports.exit(rules.refusedExitCode);return "handled";}
 }
 if(ports.snapshot){
  const code=await ports.snapshot(buildDoorOperationV1(typed,environment,sources.catalogue,rules));
  if(code!==undefined){ports.exit(code);return "handled";}
 }
 if(route.kind==="full")return "full";
 if(route.kind==="dashboard"){const code=ports.dashboard?await ports.dashboard(root,route.args,localized):await (await profilePhaseV1("door.dashboard",()=>import("./🎛️control/🟦️.ts"))).runDashboardDoorV1(root,route.args,localized);ports.exit(code);return "handled";}
 if(route.kind==="light"&&!(route.operation==="fleet"&&route.args[1]==="agents"))try{const {agentUnreadNoticeV1}=await import("../../../📮️agent-mesh/🔔️notice/🟦️.ts"),notice=agentUnreadNoticeV1(root,plan.language==="de"?"de":"en",environment);if(notice!==undefined)ports.error(notice);}catch{}
 let childStarted=false;
 const capacityRun=route.operation==="capacity"&&route.args[1]==="run",execute=async()=>{
  const settle=capacityRun?await ports.settle?.():undefined;
  const row=rules.light.find(candidate=>candidate.operation===route.operation)!,run=(await profilePhaseV1("door.light-load",()=>ports.load(route.operation)))[row.export] as (...parameters:unknown[])=>Promise<number>;
  const code=await profilePhaseV1("tool."+route.operation,()=>row.call==="args-options"
   ?run(route.args.slice(1),{environment:localized,write:ports.write,...capacityRun?{onChildStart:()=>{childStarted=true;},settle}:{}})
   :run(root,route.args.slice(1),localized,ports.write));
  ports.exit(code);
 };
 if(capacityRun)await (ports.restart??(await import("./🔄️restart/🟦️.ts")).runBuildWithRestartV1)(execute,typed,environment,()=>!childStarted);
 else await execute();
 return "handled";
}

/** 🛬️ Selects the build checkout through the shared paired-marker resolver. */
export function findBuildDoorRootV1(start:string,environment:NodeJS.ProcessEnv=process.env,stopAt?:string):string{
 return findWorkspaceRoot(start.trim()||environment.SEMIO_WORKSPACE_ROOT?.trim()||environment.REPO_ROOT?.trim()||process.cwd(),{stopAt});
}
