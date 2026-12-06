import {liveImplementationStartV1} from "../🏛️sealed/🧭️mode/🟦️.ts";
import {realpathSync} from "node:fs";

/** 🏁️ Tells whether this file is the process entry point; the door cannot import the runtime seam without leaving its startup module budget, so it compares the real paths itself, exactly as the seam does for every other module. */
const mainEntryV1=():boolean=>{const entry=process.argv[1];if(entry===undefined||entry==="")return false;try{const canonical=(path:string):string=>process.platform==="win32"?realpathSync(path).toLowerCase():realpathSync(path);return canonical(entry)===canonical(import.meta.filename);}catch{return false;}};

if(mainEntryV1()){
 {const state=await import("../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts"),{findBuildDoorRootV1}=await import("./🟦️.ts"),root=findBuildDoorRootV1(import.meta.dirname);
  state.machineStateDeclareV1(root);
  const directory=state.machineStateDirectoryV1()??root+"/.cache",program=state.machineStateProtectedV1(directory)?state.machineStateProbeProgramV1(directory):undefined,probe=program===undefined?undefined:await state.machineStateExecProbeV1(program,{folder:directory,language:"both"});
  if(probe&&!probe.ok){process.stderr.write(probe.message+"\n");process.exit(1);}}
 if(process.env.SEMIO_RUN_DIRECTORY!==undefined){const{teeRunOutputV1}=await import("../../../../../../🔨️modules/🏃️process/🏗️build/📜️run-record/🧵️tee/🟦️.ts");teeRunOutputV1(process.env);}
 const argv=process.argv.slice(2),runLive=async(root:string)=>{const{runBuildDoorMainV1}=await import("./🏃️main/🟦️.ts");await runBuildDoorMainV1(root,argv,process.env);};
 const status=argv.includes("service")&&argv.includes("host")&&argv.includes("status")?(await import("./🔭️status/🟦️.ts")).preSealHostStatusV1(argv,process.env):undefined;
 if(status){const{findBuildDoorRootV1}=await import("./🟦️.ts"),{runReadOnlyHostStatusV1}=await import("../🏡️resident/⌨️command/🌐️host/🔭️status/🟨️.mjs");process.exitCode=await runReadOnlyHostStatusV1({root:findBuildDoorRootV1(import.meta.dirname),args:status.args,languages:[status.language,...["en","de"].filter(language=>language!==status.language)]});}
 else if(liveImplementationStartV1(process.env)){const{findBuildDoorRootV1}=await import("./🟦️.ts");await runLive(findBuildDoorRootV1(import.meta.dirname));}
 else{
  const[{findSealedRootV1},{startImplementationV1}]=await Promise.all([import("../🏛️sealed/🟦️.ts"),import("../🏛️sealed/🚦️trampoline/🟦️.ts")]),root=findSealedRootV1(import.meta.dirname);
  await startImplementationV1(root,argv,process.env,()=>runLive(root));
 }
}
