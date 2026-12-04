import {existsSync} from "node:fs";
import {join} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const P=schema.definitions.Policy.const;

/** 🔎️ The `repo` binary of the account: the first of its tool directory and the launcher directory that holds it (on Windows the launcher lives in `%LOCALAPPDATA%\\semio\\launcher\\bin` and is linked into `~/.local/bin` only later), `undefined` when none does. */
export function readyRepoBinaryV1(home:string,environment:Readonly<Record<string,string|undefined>>=process.env,platform:NodeJS.Platform=process.platform):string|undefined{
 const windows=platform==="win32",name=windows?P.repoNames.windows:P.repoNames.unix;
 const directories=[...(windows?P.repoDirectories.windows:P.repoDirectories.unix).map(entry=>join(home,...entry.split("/"))),...windows&&environment[P.launcherEnvironment]!==undefined?[join(environment[P.launcherEnvironment]!,"semio","launcher","bin")]:[]];
 return directories.map(directory=>join(directory,name)).find(path=>existsSync(path));
}
