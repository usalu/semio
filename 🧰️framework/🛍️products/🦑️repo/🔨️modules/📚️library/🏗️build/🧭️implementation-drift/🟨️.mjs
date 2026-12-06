import {sayBuildV1} from "../📖️texts/🟦️.ts";
const reported=new Set;

/** 🧭️ Reports information only: this process runs the implementation it loaded, so a peer edit of the files afterwards cannot change what it runs and never fails a task. Returns the identity of the loaded code. */
export function observeImplementationDriftV1(unit,loaded,current,say=sayBuildV1){
 let now;try{now=current();}catch(error){now=error instanceof Error?error.message:String(error);}
 if(now!==loaded&&!reported.has(unit)){reported.add(unit);say("implementation.drift",{unit},"info");}
 return loaded;
}
