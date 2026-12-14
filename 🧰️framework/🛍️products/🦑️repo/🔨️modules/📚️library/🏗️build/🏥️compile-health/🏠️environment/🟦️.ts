import {existsSync} from "node:fs";
import {homedir} from "node:os";
import {nativeRepoLayoutV1} from "../../../../💻️client/🔌️mcp/📥️installation/✅️verification/🟨️.mjs";
import policy from "../🔣️.json" with {type:"json"};

/** 🏠️ The public native entry of the user installation (`~/.local/bin/repo` and its twins) when it exists, else `undefined`. */
export function healthNativeEntryV1(environment:NodeJS.ProcessEnv,home:string=homedir(),platform:NodeJS.Platform=process.platform):string|undefined{
 try{const {executable}=nativeRepoLayoutV1(platform,home,environment.LOCALAPPDATA??"");return existsSync(executable)?executable:undefined;}catch{return undefined;}
}

/** 🧭️ The environment every command of a round runs in: `repo` is the native public entry, never whatever `repo` the PATH of a long-lived sidecar names first (the portable bootstrap launcher serves every command through the TypeScript door, which refuses `cargo`: `command.cargo-native-only`). An explicit `SEMIO_REPO_BINARY` is kept; without an installed native entry nothing changes.
 * @see ../🔣️.json `repository` */
export function healthEnvironmentV1(environment:NodeJS.ProcessEnv,entry:(environment:NodeJS.ProcessEnv)=>string|undefined=healthNativeEntryV1):NodeJS.ProcessEnv{
 const variable=policy.repository.binaryVariable;
 if(environment[variable]!==undefined&&environment[variable]!=="")return environment;
 const native=entry(environment);
 return native===undefined?environment:{...environment,[variable]:native};
}
