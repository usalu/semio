import {REPO_LIGHT_WARDEN_DOORS_V1,REPO_QUIET_WARDEN_DOORS_V1} from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/🛡️warden/🟦️.ts";
/** ⌨️ The entry of the host warden (it starts in the workspace when the directory it was started from no longer exists: 2026-12-10, a successor died on `process.cwd()` and left the host unguarded): `bun 🟦️.ts [--observe] [--directory <host capacity directory>] [--within <pid>] [--handover <pid>]` runs the loop with the real machine until it has no subject for a while, its sources changed or it is terminated (SIGTERM and SIGINT resume everything it suspended, then end it). The mode is `observe` with the argument, else the content of `warden/mode` (`observe` or `enforce`), else the authored `defaultMode` of the policy.
 * @see ../🔁️loop/🟦️.ts */
import buildPolicy from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};
import capacitySchema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {dirname} from "node:path";
import {writeSync} from "node:fs";
import {fileURLToPath} from "node:url";
import {readHostCapacityPolicyV1} from "../../📏️decision/🟦️.ts";
import {sayV1} from "../../../🗣️language/📣️progress/🟦️.ts";
import {PROCESS_TEXTS_V1} from "../../../../📖️texts/🟦️.ts";
import {HOST_WARDEN_POLICY_V1,HOST_WARDEN_TABLES_V1,hostWardenMemoryPolicyV1} from "../🟦️.ts";
import {awaitHostWardenRecoveryV1,runExplicitHostWardenRecoveryV1} from "../🤝️recovery/🟦️.ts";
import {defaultHostWardenPortsV1,runHostWardenLoopV1,spawnHostWardenSuccessorV1} from "../🔁️loop/🟦️.ts";

const argv=process.argv.slice(2),directoryAt=argv.indexOf("--directory"),handoverAt=argv.indexOf("--handover"),readyAt=argv.indexOf("--ready-fd"),withinAt=argv.indexOf("--within"),controller=new AbortController();
for(const name of["SIGTERM","SIGINT"] as const)process.on(name,()=>controller.abort());
process.on("SIGHUP",()=>undefined);
if(argv[0]==="--recover"){
 const result=await runExplicitHostWardenRecoveryV1(argv.slice(1),controller.signal);
 process.stdout.write(result+"\n");process.exit(result==="replaced"?0:75);
}
const recovery=argv[0]==="--recovery-candidate",recoveredMode=recovery&&argv.length===2?await awaitHostWardenRecoveryV1(argv[1]!,controller.signal):undefined;
if(recovery&&recoveredMode===undefined)process.exit(75);

const hostPolicy=readHostCapacityPolicyV1((buildPolicy as unknown as {hostCapacity:unknown}).hostCapacity);
const ports=defaultHostWardenPortsV1({hostPolicy,observe:recoveredMode==="observe"||argv.includes("--observe"),...directoryAt>=0?{directory:argv[directoryAt+1]!}:{}});
const home=process.env.HOME??process.env.USERPROFILE??"",workspace=fileURLToPath(import.meta.url).split(/[\\/]🧰️framework[\\/]/)[0]!;
const here=(()=>{try{return process.cwd();}catch{process.chdir(workspace);return workspace;}})();
const within=withinAt>=0?Number(argv[withinAt+1]):undefined,observe=recoveredMode==="observe"||argv.includes("--observe"),directory=directoryAt>=0?argv[directoryAt+1]!:undefined;
const watermark=await(async()=>{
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
})();
const result=await runHostWardenLoopV1({ports,hostPolicy,policy:{...HOST_WARDEN_POLICY_V1,...hostWardenMemoryPolicyV1(hostPolicy)},doors:REPO_LIGHT_WARDEN_DOORS_V1,tables:{...HOST_WARDEN_TABLES_V1,never:[...HOST_WARDEN_TABLES_V1.never,...REPO_QUIET_WARDEN_DOORS_V1]},signal:controller.signal,...recovery?{exclusiveStart:true}:{},...watermark===undefined?{}:{watermark},prefixes:[here+"/",...home?[home+"/"]:[]],...handoverAt>=0?{handover:Number(argv[handoverAt+1])}:{},...within===undefined?{}:{within},...readyAt>=0&&argv[readyAt+1]==="3"?{ready:(code:string)=>{try{writeSync(3,JSON.stringify({pid:process.pid,code})+"\n");}catch{}}}:{},successor:(code,signal,onFailure)=>spawnHostWardenSuccessorV1({code,signal,onFailure,observe,...directory===undefined?{}:{directory},...within===undefined?{}:{within}})});
void result;process.exit(0);
