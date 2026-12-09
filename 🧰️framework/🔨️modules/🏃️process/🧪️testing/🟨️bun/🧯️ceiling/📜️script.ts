import { OwnedCommandFailure, ownedCommandExitCodeV1, runOwnedCommand } from "../../../🎛️owned-execution/🟦️.ts";
import { exitWithParentV1 } from "../🪦️orphans/👶️child/🟦️.ts";
import { refuseProcessV1 } from "../../../📖️texts/🟦️.ts";

/** 🧯️ Runs the selected Bun test cohort under the common ceiling, progress and child reaper. */
async function run(): Promise<number> {
 const [parent,...args]=process.argv.slice(2);
 if(parent!==String(process.ppid)||process.ppid<=1||args[0]!=="test")throw refuseProcessV1("invalid","testing.expected-guarded-bun-test-child-of-the");
 const parentGuard=exitWithParentV1(undefined, Number(parent));
 const controller=new AbortController(),cancel=()=>controller.abort();
 process.once("SIGINT",cancel);process.once("SIGTERM",cancel);
 try{
  await runOwnedCommand(process.execPath,args,process.cwd(),"bun",0,{env:process.env,signal:controller.signal,stdout:"inherit",onLine:()=>{}});
  return 0;
 }catch(error){
  if(error instanceof OwnedCommandFailure)return ownedCommandExitCodeV1(error.outcome);
  if(!controller.signal.aborted)throw error;
  const {toolLanguageV1,toolMessageV1}=await import("../../../🧰️tools/📖️registry/🟦️.ts");
  throw Error(toolMessageV1("cancelled",{tool:"bun"},toolLanguageV1(process.env)));
 }finally{parentGuard.stop();process.removeListener("SIGINT",cancel);process.removeListener("SIGTERM",cancel);}
}

try{process.exitCode=await run();}
catch(error){
 const {reportBoundaryErrorV1}=await import("../../../🏗️build/🗣️language/📣️progress/🟦️.ts");
 reportBoundaryErrorV1(error);
}
