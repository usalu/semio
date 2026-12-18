import {isAbsolute,join,resolve} from "node:path";
import {createHash} from "node:crypto";
import placement from "./🧬️placement.json" with {type:"json"};

/** 📍️ Resolves the dedicated Rust partition bound to the explicitly declared machine state. */
export function rustPartitionPlacementV1(environment:Readonly<Record<string,string|undefined>>=process.env,platform:NodeJS.Platform=process.platform):string|undefined{
 const value=environment[placement.environment];if(value===undefined||value==="")return undefined;
 const state=environment[placement.stateEnvironment];
 const home=environment[placement.darwin.homeEnvironment];
 const expected=state&&platform==="darwin"&&home&&isAbsolute(home)&&resolve(home)===home&&!/\p{Cc}/u.test(home)?join(home,placement.darwin.directory,createHash("sha256").update(state).digest("hex").slice(0,placement.darwin.hashCharacters),placement.darwin.mount,placement.darwin.partition):state&&platform!=="darwin"?join(state,...placement.components):undefined;
 if(!state||!isAbsolute(state)||resolve(state)!==state||/\p{Cc}/u.test(state)||!isAbsolute(value)||resolve(value)!==value||value.length>placement.maximumPathCharacters||value!==expected||/\p{Cc}/u.test(value))throw Error("Exact dedicated Rust partition placement for machine state required");
 return value;
}
