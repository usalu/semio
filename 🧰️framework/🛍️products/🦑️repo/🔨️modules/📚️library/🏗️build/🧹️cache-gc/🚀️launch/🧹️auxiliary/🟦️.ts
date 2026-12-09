import {readFile} from "node:fs/promises";
import {join} from "node:path";
import {repoCacheDirectory} from "../../../../⚡️caching/📍️path/🟦️.ts";
import {CACHE_SIZE_FILE_V1,cacheLedgerV1,cacheRootDirectoryV1,cacheTextV1,readCacheSizeLedgerV1,type CacheLedgerV1,type CacheSizeLedgerV1} from "../../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import {SCHEDULED_COLLECTORS_V1,budgetSweepDecisionV1,scheduledCollectorDecisionV1,type BudgetSweepDecisionV1} from "../../🧮️sweep/🟦️.ts";
import {nxToolingStoreBoundPolicyV1} from "../../../../⚡️caching/🚀️bootstrap/🛠️tools/🧹️retention/🎚️store-bound/🟦️.ts";
import {backgroundCacheCollectorCommandV1,collectorPortsDefaultsV1,launchCollectorV1,mountedToolsFreeBytesV1,type CollectorTargetV1,type GraphCollectorDecisionV1,type GraphCollectorPortsV1} from "../🟦️.ts";

const nxToolingTarget:CollectorTargetV1=Object.freeze({area:"nx-tooling",arguments:["--area=nx-tooling,nx-tmp"],name:"nx-tooling-collector",failed:"nxTooling.launch.failed",intervalMs:nxToolingStoreBoundPolicyV1().intervalMs});

/** 🧶️ Starts the Nx toolkit store collector as a detached, low-priority `repo cache gc --area=nx-tooling,nx-tmp` (output in `nx-tooling-collector.log` of the build area) below the soft free-space threshold the ledger declares for the tools image; single-flight (one launch per interval of the bound policy, and the collector itself takes a lease without waiting), never waits for it and never fails the writer. Returns the decision taken. */
export async function launchNxToolingCollectorV1(workspace:string,availableBytes:number,overrides:Partial<GraphCollectorPortsV1>={},ledger?:CacheLedgerV1):Promise<GraphCollectorDecisionV1>{return launchCollectorV1(workspace,availableBytes,nxToolingTarget,overrides,ledger);}

/** 🧰️ What any Nx run does about a pressed tools image: it reads the free space of the mounted image (`undefined` means not mounted, which counts as free) and launches the single-flight background collector below the soft threshold. Never waits, never throws. */
export async function launchNxToolingCollectorIfPressedV1(workspace:string,overrides:Partial<GraphCollectorPortsV1>={},measure:(workspace:string)=>number|undefined=mountedToolsFreeBytesV1):Promise<GraphCollectorDecisionV1|"unmounted">{
 try{
  const available=measure(workspace);
  return available===undefined?"unmounted":await launchNxToolingCollectorV1(workspace,available,overrides);
 }catch{return "unmounted";}
}

/** 🧹️ What every heavy command does about caches over their budget: it reads the size ledger (a small file, no tree is walked) and the stamp of the last launch and starts the detached, low-priority, single-flight `repo cache gc --area=…` of the due areas (the interval and over-budget rules of the sweep); never waits, never throws. Free-space triggers only fire when an image is nearly full, so loose and nested areas stayed over their budget for days until somebody ran `repo cache gc`. Returns the decision taken. */
export async function launchBudgetSweepIfDueV1(workspace:string,overrides:Partial<GraphCollectorPortsV1>={},ledger:CacheLedgerV1=cacheLedgerV1(),sizes?:CacheSizeLedgerV1):Promise<BudgetSweepDecisionV1["decision"]|"failed">{
 await launchScheduledCollectorsIfDueV1(workspace,overrides);
 try{
  const ports={...collectorPortsDefaultsV1(),...overrides},stamp=repoCacheDirectory(workspace,"build","budget-sweep.stamp"),log=repoCacheDirectory(workspace,"build","budget-sweep.log"),status=repoCacheDirectory(workspace,"build","budget-sweep.status.json"),now=ports.now();
  const recorded=sizes??await readFile(join(cacheRootDirectoryV1(workspace,ledger,"repository"),CACHE_SIZE_FILE_V1),"utf8").then(text=>readCacheSizeLedgerV1(JSON.parse(text)),()=>({version:1 as const,records:{}})),decision=budgetSweepDecisionV1({ledger,sizes:recorded,nowMs:now,lastLaunchMs:await ports.readStamp(stamp)});
  if(decision.decision!=="launch")return decision.decision;
  try{
   await ports.writeStamp(stamp);
   const [command,args,env]=backgroundCacheCollectorCommandV1(workspace,["--area="+decision.areas.join(",")],ports.environment,ports.command);
   ports.start(command,args,{cwd:workspace,env,log});
  }
  catch(error){
   const message=String((error as Error).message);
   try{await ports.writeStatus(status,JSON.stringify({version:1,atMs:now,state:"failed",message})+"\n");}catch(statusError){ports.report("status: "+String((statusError as Error).message));}
   ports.report(["en","de"].map(language=>cacheTextV1(language as "en"|"de","gc.budget.launch.failed",{message})).join("\n"));
   return "failed";
  }
  return "launch";
 }catch{return "enough";}
}


/** 🗓️ Starts every scheduled collector (`SCHEDULED_COLLECTORS_V1`) whose interval has passed as a detached, low-priority, single-flight `repo cache gc` of its own (output in `<name>.log` of the build area); never waits, never throws. Returns the names it launched. */
export async function launchScheduledCollectorsIfDueV1(workspace:string,overrides:Partial<GraphCollectorPortsV1>={}):Promise<readonly string[]>{
 const ports={...collectorPortsDefaultsV1(),...overrides},launched:string[]=[];
 for(const entry of SCHEDULED_COLLECTORS_V1){
  try{
   const stamp=repoCacheDirectory(workspace,"build",entry.name+".stamp"),log=repoCacheDirectory(workspace,"build",entry.name+".log"),status=repoCacheDirectory(workspace,"build",entry.name+".status.json"),now=ports.now();
   if(scheduledCollectorDecisionV1({nowMs:now,lastLaunchMs:await ports.readStamp(stamp),intervalMilliseconds:entry.intervalMilliseconds})!=="launch")continue;
   try{
    await ports.writeStamp(stamp);
    const [command,args,env]=backgroundCacheCollectorCommandV1(workspace,entry.arguments,ports.environment,ports.command);
    ports.start(command,args,{cwd:workspace,env,log});
    launched.push(entry.name);
   }catch(error){
    const message=String((error as Error).message);
    try{await ports.writeStatus(status,JSON.stringify({version:1,atMs:now,state:"failed",message})+"\n");}catch(statusError){ports.report("status: "+String((statusError as Error).message));}
    ports.report(["en","de"].map(language=>cacheTextV1(language as "en"|"de","gc.budget.launch.failed",{message})).join("\n"));
   }
  }catch{}
 }
 return Object.freeze(launched);
}
