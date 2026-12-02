import {join,resolve} from "node:path";
import {resolveLanguageV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import {brokenOwnerV1,brokenPeersV1,brokenSelfV1} from "../../💥️broken/🛰️shard/🟦️.ts";
import {journalMachineV1} from "../../📜️change-journal/🟦️.ts";
import {landCacheDirectoryV1,readLandPolicyV1} from "../../🚉️land/🟦️.ts";
import {readRustPolicyV1,rustGraphV1} from "../../🦀️rust-change/🟦️.ts";
import {rustSourcePortV1} from "../../🦀️rust-change/🚦️gate/🟦️.ts";
import {healthLandingsReadV1,healthPlanV1,healthRevisionV1} from "../🟦️.ts";
import {healthRoundV1,healthWatchV1,type HealthRoundPortsV1} from "../🏃️round/🟦️.ts";
import {healthTextV1} from "../📖️texts/🟦️.ts";

/** 🔌️ The seams of the command; tests replace them. */
export type HealthCommandPortsV1=Readonly<{round?:HealthRoundPortsV1;signal?:AbortSignal}>;

/** 🏥️ Runs `repo fleet schedule [--once|--watch] [--plan]`: one round of the compile health schedule (default), rounds until cancelled, or only the plan (every job with the machine that owns it, nothing compiled). A round compiles every crate with its tests for the host and every wasm-shipped or wasm-gated crate for the wasm target, for the current tree revision, only while the machine is idle and at the lowest priority, and publishes the compile health record of this machine under its origin in the fleet store, where `repo fleet status --section health` merges it. */
export async function runHealthCliV1(root:string,args:readonly string[],environment:NodeJS.ProcessEnv,write:(line:string)=>void,ports:HealthCommandPortsV1={}):Promise<number>{
 const languages:readonly ("en"|"de")[]=[resolveLanguageV1(["en","de"] as const,args,environment).language];
 const rest=args.filter((argument,at,all)=>argument!=="--lang"&&!argument.startsWith("--lang=")&&all[at-1]!=="--lang"),flags=rest.slice(1),known=["--once","--watch","--plan"];
 if(rest[0]!=="schedule"||flags.some(flag=>!known.includes(flag))||flags.includes("--once")&&flags.includes("--watch")){for(const language of languages)write(healthTextV1(language,"usage"));return 2;}
 const machine=journalMachineV1(root,environment);
 if(machine===undefined){for(const language of languages)write(healthTextV1(language,"machine.missing"));return 1;}
 const land=readLandPolicyV1(),landings=()=>healthLandingsReadV1({landings:resolve(root,land.locks.root,land.landings.file),rollbacks:join(landCacheDirectoryV1(root,environment),"rollback")});
 if(flags.includes("--plan")){
  const graph=rustGraphV1(root),port=rustSourcePortV1(root,graph,readRustPolicyV1()),self=brokenSelfV1(machine.origin),peers=brokenPeersV1(machine.store,Date.now(),self),idle=peers.filter(peer=>peer.idle).map(peer=>peer.origin);
  const plan=healthPlanV1(graph,crate=>port.text(crate)),revision=healthRevisionV1(landings()).id;
  for(const language of languages){write(healthTextV1(language,"plan.head",{revision,jobs:plan.length}));for(const job of plan)write(healthTextV1(language,"plan.line",{family:job.family,workspace:job.workspace,crates:job.crates.length,owner:brokenOwnerV1(job.id,idle)??machine.origin}));}
  return 0;
 }
 const control=new AbortController(),abort=():void=>control.abort();
 process.on("SIGINT",abort);process.on("SIGTERM",abort);
 const snapshot:NonNullable<HealthRoundPortsV1["snapshot"]>=async live=>{
  const [{snapshotAcquireV1},{snapshotBaseV1}]=await Promise.all([import("../../📸️snapshot/⏩️advance/🟦️.ts"),import("../../📸️snapshot/🟦️.ts")]),base=await snapshotBaseV1(live,environment);
  const receipt=await snapshotAcquireV1({root:live,lane:"compile-health",mode:"root",base,build:true},{store:machine.store});
  return {root:receipt!.snapshotRoot,digest:receipt!.digest};
 };
 const round:HealthRoundPortsV1={snapshot,landings,notice:write,languages,environment,signal:ports.signal??control.signal,...ports.round};
 try{
  const request={root,origin:machine.origin,store:machine.store};
  if(flags.includes("--watch"))await healthWatchV1(request,round);
  else await healthRoundV1(request,round);
  return 0;
 }finally{process.off("SIGINT",abort);process.off("SIGTERM",abort);}
}
