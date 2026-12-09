import "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/📤️output/🚪️entry/🟦️.ts";
import {buildDoorOperationV1,buildDoorProcessPortsV1,buildDoorStaysQuietV1,runBuildDoorV1,startBuildDoorLivenessV1} from "../🟦️.ts";
import {profileMarkV1,profilePhaseV1} from "../../⏱️profile/🟨️.mjs";
import {guardStandardStreamsV1} from "../../../../../../../🔨️modules/⚙️runtime/🏁️main/🟦️.ts";

/** 🚪️ Runs the front door of one command line: what needs no build implementation is answered here, every other command is handed to the build script inside the restart supervisor. This is the body the `repo` entry script runs, and the body the sealed snapshot runs when the entry script starts it from the store.
 * @see ../../🏛️sealed/🚦️trampoline/🟦️.ts */
export async function runBuildDoorMainV1(root:string,typed:readonly string[],environment:NodeJS.ProcessEnv=process.env,hold:()=>Promise<()=>void>=async()=>(await import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🪪️hold/🟦️.ts")).holdPreTicketWardenClaimV1("repo-door")):Promise<void>{
 guardStandardStreamsV1();
 if(environment.SEMIO_RUN_DIRECTORY!==undefined){const {finishRunFromEnvironmentV1,finishRunOnSignalsV1}=await import("../../../../../../../🔨️modules/🏃️process/🏗️build/📜️run-record/🟦️.ts");process.once("exit",code=>{try{finishRunFromEnvironmentV1(environment,code);}catch{}});
  finishRunOnSignalsV1(environment);
 }
 profileMarkV1("boot.main");
 let argv=typed,source:"snapshot"|"live"|undefined,pin:string|undefined;
 try{
  if(typed.some(word=>/^--(source|snapshot)(=|$)/u.test(word))&&buildDoorOperationV1(typed,environment)[0]==="run"){
   const {snapshotSourceRefusalV1,takeSnapshotSourceOptionV1}=await import("../../📸️snapshot/🎯️source/🟦️.ts"),taken=takeSnapshotSourceOptionV1(typed,environment);
   argv=taken.argv;source=taken.choice;pin=taken.pin;
   if(source==="snapshot"&&["off","0","false"].includes(environment.SEMIO_SOURCE_SNAPSHOT_MODE??"")&&environment.SEMIO_SOURCE_SNAPSHOT===undefined)throw snapshotSourceRefusalV1(environment,"source.disabled");
  }
 }catch(error){console.error(error instanceof Error?error.message:String(error));process.exitCode=2;return;}
 let releaseClaim:()=>void=()=>undefined,claimed=false;
 const claim=async():Promise<void>=>{if(claimed)return;claimed=true;releaseClaim=await hold().catch(()=>()=>undefined);};
 const ports={...buildDoorProcessPortsV1(),claim};
 let finishSnapshot:((signal?:AbortSignal)=>Promise<void>)|undefined;
 const snapshot=environment.SEMIO_SOURCE_SNAPSHOT===undefined&&environment.SEMIO_SOURCE_SNAPSHOT_MODE!=="off"
  ? async(operation:readonly string[])=>{
   if(source===undefined&&pin===undefined&&environment.SEMIO_SNAPSHOT_TERMINAL_REQUEST===undefined&&!Object.hasOwn((await import("../../📸️snapshot/🔣️.json",{with:{type:"json"}})).default.commands,operation[0]??""))return undefined;
   await claim();
   return(await import("../../📸️snapshot/🚪️door/🟦️.ts")).snapshotDoorV1(root,argv,operation,environment,finish=>{finishSnapshot=finish;},{...source===undefined?{}:{source},...pin===undefined?{}:{pin}});
  }
  : undefined;
 try{
  if(await runBuildDoorV1(root,argv,environment,{...ports,snapshot})!=="full")return;
  const stopLiveness=buildDoorStaysQuietV1(argv,environment)?()=>undefined:startBuildDoorLivenessV1(environment);
  try{
   const {runBuildWithRestartV1}=await import("../🔄️restart/🟦️.ts");
   await profilePhaseV1("cli.run",()=>runBuildWithRestartV1(async()=>{
    const {runBuildCliV1}=await import("../../📜️script.ts");await runBuildCliV1(root,argv);
   },argv).catch(async error=>{
    const {reportBoundaryErrorV1}=await import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📣️progress/🟦️.ts");
    reportBoundaryErrorV1(error);
   }));
  }finally{stopLiveness();releaseClaim();}
 }finally{
  releaseClaim();
  if(finishSnapshot){
   const controller=new AbortController();
   const interrupt=()=>{controller.abort();process.exitCode=130;},terminate=()=>{controller.abort();process.exitCode=143;};
   process.once("SIGINT",interrupt);process.once("SIGTERM",terminate);
   try{await finishSnapshot(controller.signal);}finally{process.off("SIGINT",interrupt);process.off("SIGTERM",terminate);}
  }
 }
}
