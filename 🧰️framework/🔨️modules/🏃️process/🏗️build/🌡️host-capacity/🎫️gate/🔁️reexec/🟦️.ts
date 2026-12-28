/** 🔁️ The re-exec of a TypeScript client that meets a stale binary (a contract of the checkout newer than it reads; a ledger row of a newer format is none, it is counted as a foreign row): it runs the original command line again, published by the native launcher in the argv variable, in the binary of the generation `current.json` names, with a counter in the environment so it can never spin; the native door (`reinstall::heal`) does the same for native callers.
 * @see ../../🧬️schema/🔣️.json (`Protocol`)
 * @see ../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🛂️admission/🔁️reinstall/🦀️.rs */
import {spawnSync} from "node:child_process";
import {existsSync,readFileSync} from "node:fs";
import {homedir} from "node:os";
import {posix,win32} from "node:path";
import schema from "../../🧬️schema/🔣️.json";
import reinstall from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🛂️admission/🧬️schema/🔁️reinstall.json";
import layout from "../../../🏠️machine-state/🧬️schema/📍️install-layout.json";

const protocol=schema.definitions.Protocol.const;

/** 🗂️ The root of the user installation (`current.json`, the generations below `g`) of a platform, from the installation schema the native door reads (`unixReceiptDirectory` below the home, `windowsDirectory` below `LOCALAPPDATA`); `undefined` when the platform's base directory is not absolute. */
export function hostInstallRootV1(platform:NodeJS.Platform,environment:Readonly<Record<string,string|undefined>>,home:string):string|undefined{
 const windows=platform==="win32",path=windows?win32:posix,base=windows?environment.LOCALAPPDATA:home;
 if(base===undefined||!path.isAbsolute(base))return undefined;
 return path.join(base,...(windows?layout.windowsDirectory:layout.unixReceiptDirectory));
}

export type HostReexecPlanV1=Readonly<{binary:string;args:readonly string[];environment:Readonly<Record<string,string|undefined>>}>;

/** 🧭️ The plan of the re-exec: `undefined` when the original command line is unknown or not an array of strings, the counter reached `maximumReexecs`, the opt-out `SEMIO_REPO_SELF_REINSTALL=off` is set, or no generation binary exists. */
export function hostReexecPlanV1(environment:Readonly<Record<string,string|undefined>>,root:string|undefined=hostInstallRootV1(process.platform,process.env,homedir()),exists:(path:string)=>boolean=existsSync,read:(path:string)=>string=path=>readFileSync(path,"utf8")):HostReexecPlanV1|undefined{
 const path=process.platform==="win32"?win32:posix;
 if(environment.SEMIO_REPO_SELF_REINSTALL==="off"||root===undefined)return undefined;
 const used=Number(environment[protocol.reexecEnvironment]??0);
 if(!Number.isSafeInteger(used)||used>=protocol.maximumReexecs)return undefined;
 let args:unknown;
 try{args=JSON.parse(environment[reinstall.argvEnvironment]??"null");}catch{return undefined;}
 if(!Array.isArray(args)||!args.every(word=>typeof word==="string"))return undefined;
 let generation:unknown;
 try{generation=(JSON.parse(read(path.join(root,"current.json"))) as {generation?:unknown}).generation;}catch{return undefined;}
 if(typeof generation!=="string"||!/^[0-9a-f]{64}$/u.test(generation))return undefined;
 const binary=path.join(root,"g",generation,process.platform==="win32"?layout.binaryName+layout.windowsExecutableSuffix:layout.binaryName);
 return exists(binary)?Object.freeze({binary,args:Object.freeze(args as string[]),environment:Object.freeze({...environment,[protocol.reexecEnvironment]:String(used+1)})}):undefined;
}

/** 🧷️ `search` (a PATH value) with every entry that pins one generation of the installation (`<root>/g/<sha256>`) replaced by the public directory, whose launcher every install replaces, so a long-lived process resolves the current `repo` at each spawn; without that launcher by the directory of the generation `current.json` names; unchanged when neither exists. Later duplicates are dropped.
 * @see ../../🧪️tests/🔁️reexec/🧫️follow/🐍️.py */
export function followRepoInstallationV1(search:string,platform:NodeJS.Platform,environment:Readonly<Record<string,string|undefined>>,home:string,exists:(path:string)=>boolean=existsSync,read:(path:string)=>string=path=>readFileSync(path,"utf8")):string{
 const windows=platform==="win32",path=windows?win32:posix,root=hostInstallRootV1(platform,environment,home);
 if(root===undefined)return search;
 const generations=path.join(root,"g")+path.sep,entries=search.split(path.delimiter);
 const pinned=(entry:string):boolean=>{const full=path.normalize(entry);return full.startsWith(generations)&&/^[0-9a-f]{64}[\\/]?$/u.test(full.slice(generations.length));};
 if(!entries.some(pinned))return search;
 const launcher=windows?path.join(root,layout.windowsPublicDirectory):path.join(home,...layout.unixDirectory),binary=windows?layout.binaryName+layout.windowsExecutableSuffix:layout.binaryName;
 let current:string|undefined;
 if(exists(path.join(launcher,binary)))current=launcher;
 else try{const generation=(JSON.parse(read(path.join(root,"current.json"))) as {generation?:unknown}).generation;if(typeof generation==="string"&&/^[0-9a-f]{64}$/u.test(generation)&&exists(path.join(generations,generation,binary)))current=path.join(generations,generation);}catch{}
 return current===undefined?search:[...new Set(entries.map(entry=>pinned(entry)?current:entry))].join(path.delimiter);
}

/** 🧷️ [[followRepoInstallationV1]] applied to the PATH variable of an environment (`Path` on Windows), in place. */
export function followRepoInstallationEnvironmentV1<T extends Record<string,string|undefined>>(environment:T,platform:NodeJS.Platform=process.platform,home:string=homedir()):T{
 const name=Object.keys(environment).find(key=>platform==="win32"?key.toUpperCase()==="PATH":key==="PATH");
 if(name!==undefined&&environment[name]!==undefined)(environment as Record<string,string|undefined>)[name]=followRepoInstallationV1(environment[name]!,platform,environment,home);
 return environment;
}

/** 🚀️ Runs the plan to its end and returns its exit status (the caller exits with it); `undefined` when there is no plan. */
export function reexecOutdatedV1(environment:Readonly<Record<string,string|undefined>>=process.env,plan:HostReexecPlanV1|undefined=hostReexecPlanV1(environment)):number|undefined{
 if(plan===undefined)return undefined;
 const run=spawnSync(plan.binary,[...plan.args],{stdio:"inherit",env:plan.environment as NodeJS.ProcessEnv});
 return run.status??1;
}
