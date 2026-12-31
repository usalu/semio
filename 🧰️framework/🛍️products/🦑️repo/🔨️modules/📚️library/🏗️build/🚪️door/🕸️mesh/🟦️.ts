import {buildDoorOperationV1,planBuildDoorV1} from "../🟦️.ts";
import policy from "../../🏛️sealed/🔣️.json" with {type:"json"};

/** 🕸️ The arguments of a validated `fleet mesh` command, `undefined` for every other command: the mesh command only checks its words and launches the installed mesh script, so the door runs it itself instead of starting two sealed processes around a call of a tenth of a second. A promotion, a chosen build tool or graph policy, a refused command and a request for help keep the full way.
 * @see ../../🚢️fleet-status/🕸️mesh/⌨️command/🟦️.ts
 * @see ./🧬️schema/🔣️.json */
export function preSealMeshV1(typed:readonly string[],environment:NodeJS.ProcessEnv):readonly string[]|undefined{
 const boundary=typed.indexOf("--"),head=boundary<0?typed:typed.slice(0,boundary),mode=(environment[policy.modeVariable]||policy.defaultMode).toLowerCase();
 if(!policy.modes.includes(mode)||mode==="promote"||environment.SEMIO_BUILD_TOOL!==undefined||head.some(word=>/^--(?:tool|graph-policy)(?:=|$)/u.test(word)))return undefined;
 try{
  const selected=buildDoorOperationV1(typed,environment);
  if(selected[0]!=="fleet"||selected[1]!=="mesh"||planBuildDoorV1(typed,environment).route.kind!=="light")return undefined;
  const at=head.findLastIndex(word=>word==="--language"||word.startsWith("--language=")),language=at<0?undefined:head[at]!.includes("=")?head[at]!.slice(11):head[at+1];
  return [...language===undefined?[]:["--language="+language],...selected.slice(2)];
 }catch{return undefined;}
}

