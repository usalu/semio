import {buildDoorOperationV1,planBuildDoorV1} from "../🟦️.ts";
import policy from "../../🏛️sealed/🔣️.json" with {type:"json"};

/** 🔭 Selects only a validated read-only status request before the implementation seal. */
export function preSealHostStatusV1(args:readonly string[],environment:NodeJS.ProcessEnv):Readonly<{args:readonly string[];language:string}>|undefined{
 const mode=(environment[policy.modeVariable]||policy.defaultMode).toLowerCase();
 if(!policy.modes.includes(mode)||mode==="promote"||environment.SEMIO_BUILD_TOOL!==undefined||args.some(arg=>arg==="--tool"||arg.startsWith("--tool=")||arg==="--graph-policy"||arg.startsWith("--graph-policy=")))return;
 try{
  const plan=planBuildDoorV1(args,environment),selected=buildDoorOperationV1(args,environment);
  if(plan.route.kind!=="full"||selected[0]!=="service"||selected[1]!=="host"||selected[2]!=="status"||selected.slice(3).some(arg=>arg!=="--json"&&arg!=="--output=json"))return;
  return {args:selected.slice(2),language:plan.language};
 }catch{return;}
}
