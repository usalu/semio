import {REPO_LIGHT_WARDEN_DOORS_V1,REPO_QUIET_WARDEN_DOORS_V1} from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/🛡️warden/🟦️.ts";
/** ⌨️ The entry of the host warden (it starts in the workspace when the directory it was started from no longer exists: 2026-12-10, a successor died on `process.cwd()` and left the host unguarded): `bun 🟦️.ts [--observe] [--directory <host capacity directory>] [--within <pid>]` runs the loop with the real machine until it has no subject for a while, its sources changed or it is terminated (SIGTERM and SIGINT resume everything it suspended, then end it). The mode is `observe` with the argument, else the content of `warden/mode` (`observe` or `enforce`), else the authored `defaultMode` of the policy.
 * @see ../🔁️loop/🟦️.ts */
import buildPolicy from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};
import capacitySchema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {dirname,join} from "node:path";
import {closeSync,constants,fstatSync,lstatSync,openSync,readSync} from "node:fs";
import {setTimeout as sleep} from "node:timers/promises";
import {readProcessStartV1} from "../../../../🔖️identity/🟦️.ts";
import {fileURLToPath} from "node:url";
import {readHostCapacityPolicyV1} from "../../📏️decision/🟦️.ts";
import {sayV1} from "../../../🗣️language/📣️progress/🟦️.ts";
import {PROCESS_TEXTS_V1} from "../../../../📖️texts/🟦️.ts";
import {HOST_WARDEN_POLICY_V1,HOST_WARDEN_TABLES_V1,hostWardenMemoryPolicyV1,isHostWardenV1} from "../🟦️.ts";
import {awaitHostWardenRecoveryV1,runExplicitHostWardenRecoveryV1} from "../🤝️recovery/🟦️.ts";
import {awaitWardenSuccessorV1,wardenSuccessorChannelV1,type WardenOwnerV1} from "../🤝️handover/🟦️.ts";
import {defaultHostWardenPortsV1,hostWardenCodeDigestV1,runHostWardenLoopV1,spawnHostWardenSuccessorV1,wardenProcessStartV1} from "../🔁️loop/🟦️.ts";

const argv=process.argv.slice(2),directoryAt=argv.indexOf("--directory"),handoverAt=argv.indexOf("--handover"),withinAt=argv.indexOf("--within"),controller=new AbortController();
for(const name of["SIGTERM","SIGINT"] as const)process.on(name,()=>controller.abort());
process.on("SIGHUP",()=>undefined);
if(argv[0]==="--recover"){
 const result=await runExplicitHostWardenRecoveryV1(argv.slice(1),controller.signal);
 process.stdout.write(result+"\n");process.exit(result==="replaced"?0:75);
}
const recovery=argv[0]==="--recovery-candidate",recoveredMode=recovery&&argv.length===2?await awaitHostWardenRecoveryV1(argv[1]!,controller.signal):undefined;
if(recovery&&recoveredMode===undefined)process.exit(75);

const directory=directoryAt>=0?argv[directoryAt+1]!:undefined;
const hostPolicy=readHostCapacityPolicyV1((buildPolicy as unknown as {hostCapacity:unknown}).hostCapacity);
const ports=defaultHostWardenPortsV1({hostPolicy,observe:recoveredMode==="observe"||argv.includes("--observe"),...directory===undefined?{}:{directory}});
let handedCode:string|undefined;
if(handoverAt>=0){
 const lock=join(ports.directory,HOST_WARDEN_POLICY_V1.lockFile);
 handedCode=await awaitWardenSuccessorV1(argv[handoverAt+1]??"",HOST_WARDEN_POLICY_V1.handoverWaitMilliseconds,{
  pid:process.pid,now:Date.now,parent:()=>process.ppid,birth:readProcessStartV1,startOf:wardenProcessStartV1,source:hostWardenCodeDigestV1,
  lock:()=>{
   let descriptor:number|undefined;
   try{
    const before=lstatSync(lock,{bigint:true,throwIfNoEntry:false});
    if(!before)return;
    if(!before.isFile()||before.nlink!==1n||before.size>1024n)return null;
    descriptor=openSync(lock,constants.O_RDONLY|(constants.O_NONBLOCK??0)|(constants.O_NOFOLLOW??0));
    const same=(facts:NonNullable<typeof before>)=>facts.isFile()&&facts.dev===before.dev&&facts.ino===before.ino&&facts.size===before.size&&facts.mtimeNs===before.mtimeNs&&facts.ctimeNs===before.ctimeNs&&facts.nlink===1n;
    if(!same(fstatSync(descriptor,{bigint:true})))return null;
    const bytes=Buffer.alloc(1025),length=readSync(descriptor,bytes,0,bytes.length,0);
    if(BigInt(length)!==before.size||!same(fstatSync(descriptor,{bigint:true}))||!same(lstatSync(lock,{bigint:true})))return null;
    const value:unknown=JSON.parse(bytes.subarray(0,length).toString("utf8"));
    return isHostWardenV1("Lock",value)?value as WardenOwnerV1:null;
   }catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return;return null;}
   finally{if(descriptor!==undefined)closeSync(descriptor);}
  },
  ...wardenSuccessorChannelV1(),
  sleep:(ms,signal)=>sleep(ms,undefined,{signal}),
 },controller.signal);
 if(handedCode===undefined)process.exit(75);
}

const home=process.env.HOME??process.env.USERPROFILE??"",workspace=fileURLToPath(import.meta.url).split(/[\\/]🧰️framework[\\/]/)[0]!;
const here=(()=>{try{return process.cwd();}catch{process.chdir(workspace);return workspace;}})();
const within=withinAt>=0?Number(argv[withinAt+1]):undefined,observe=recoveredMode==="observe"||argv.includes("--observe");
const createWatermark=async()=>{
 try{
  const{createRealDiskWatermarkV1}=await import("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🔌️real/🟦️.ts");
  const{verifiedRepoDispatcherV1,publishDiskWatermarkDispatcherV1}=await import("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🔌️real/🟦️.ts");
  const{nativeRepoLayoutV1}=await import("../../../../../../🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/✅️verification/🟨️.mjs");
  const dispatcher=verifiedRepoDispatcherV1(process.env,()=>{try{return nativeRepoLayoutV1(process.platform,home,process.env.LOCALAPPDATA??"").executable;}catch{return undefined;}});
  publishDiskWatermarkDispatcherV1(ports.directory,dispatcher);
  if(dispatcher===undefined)sayV1(PROCESS_TEXTS_V1,"warden.dispatcher-missing",{},"warn");
  const{SEMIO_REPO_BINARY:_stale,...inherited}=process.env;
  const environment={...inherited,...dispatcher===undefined?{}:{SEMIO_REPO_BINARY:dispatcher},[capacitySchema.definitions.Protocol.const.directoryEnvironment]:dirname(ports.directory)};
  return createRealDiskWatermarkV1({workspace,wardenDirectory:ports.directory,environment});
 }catch(error){sayV1(PROCESS_TEXTS_V1,"warden.disk-watermark-unavailable",{reason:String((error as Error)?.message??error).split("\n")[0]!},"warn");return undefined;}
};
const result=await runHostWardenLoopV1({ports,hostPolicy,policy:{...HOST_WARDEN_POLICY_V1,...hostWardenMemoryPolicyV1(hostPolicy)},
 doors:REPO_LIGHT_WARDEN_DOORS_V1,tables:{...HOST_WARDEN_TABLES_V1,never:[...HOST_WARDEN_TABLES_V1.never,...REPO_QUIET_WARDEN_DOORS_V1]},
 signal:controller.signal,exclusiveStart:recovery||handedCode!==undefined,code:handedCode,createWatermark,
 prefixes:[here+"/",...home?[home+"/"]:[]],within,
 successor:(owner,code,deadline,onFailure)=>spawnHostWardenSuccessorV1({owner,code,deadline,onFailure,observe,directory,within})});
void result;process.exit(0);
