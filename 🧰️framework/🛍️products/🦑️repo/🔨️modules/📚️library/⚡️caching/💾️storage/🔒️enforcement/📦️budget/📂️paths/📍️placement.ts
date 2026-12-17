import {isAbsolute,join,normalize} from "node:path";
import placement from "./🧬️placement.json" with {type:"json"};

/** 📍️ Resolves the dedicated Rust partition only inside the explicitly declared machine state. */
export function rustPartitionPlacementV1(environment:Readonly<Record<string,string|undefined>>=process.env):string|undefined{
 const value=environment[placement.environment];if(value===undefined||value==="")return undefined;
 const state=environment[placement.stateEnvironment];
 if(!state||!isAbsolute(state)||normalize(state)!==state||!isAbsolute(value)||normalize(value)!==value||value.length>placement.maximumPathCharacters||value!==join(state,...placement.components)||/[\u0000-\u001f\u007f]/u.test(value))throw Error("Exact dedicated Rust partition placement inside machine state required");
 return value;
}
