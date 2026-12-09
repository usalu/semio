import{realpathSync}from"node:fs";
import{join}from"node:path";
import policy from "./🔣️.json" with {type:"json"};

const resolved=(path:string):string|undefined=>{try{return realpathSync(path);}catch{return undefined;}};

const plainName=(text:string):boolean=>!text.includes("/");
const rootEnd=(path:string,root:Readonly<{prefix:string;suffix?:string}>):number|undefined=>{
 if(!path.startsWith(root.prefix))return undefined;
 if(root.suffix===undefined)return root.prefix.length;
 const rest=path.slice(root.prefix.length),slash=rest.indexOf("/"),inside=root.suffix.indexOf("/");
 if(slash<0||slash<inside||!rest.slice(slash-inside).startsWith(root.suffix))return undefined;
 return root.prefix.length+slash-inside+root.suffix.length;
};
const defaultSdk=(path:string):boolean=>policy.roots.some(root=>policy.platforms.some(platform=>{
 const tail=platform+policy.sdk;
 if(!path.endsWith(tail))return false;
 const head=path.slice(0,path.length-tail.length);
 if(root.suffix===undefined)return head===root.prefix;
 return head.length>=root.prefix.length+root.suffix.length&&head.startsWith(root.prefix)&&head.endsWith(root.suffix)&&plainName(head.slice(root.prefix.length,head.length-root.suffix.length));
}));
const injectedSearchPath=(value:string,separator:string):boolean=>{
 const entries=value.split(separator);
 if(entries.at(-1)==="")entries.pop();
 return entries.length>0&&entries.every(entry=>policy.roots.some(root=>rootEnd(entry,root)!==undefined));
};

/** 🧭️ The versionless SDK directory xcrun picks by default, resolved to its real path: the developer directory is `DEVELOPER_DIR`, else the one `xcode-select` links, else the first of the policy that has an SDK; `undefined` when the host has none. No process is started.
 * @see ./🔣️.json */
export function defaultSdkRealPathV1(environment:Readonly<Record<string,string|undefined>>):string|undefined{
 const developer=environment.DEVELOPER_DIR||resolved(policy.selectionLink),directories=developer===undefined?policy.developerDirectories:[developer,...policy.developerDirectories];
 for(const directory of directories)for(const sdk of policy.sdkDirectories){const real=resolved(join(directory,sdk));if(real!==undefined)return real;}
 return undefined;
}

/** 🍎️ Drops the variables the macOS xcrun shim injects (`SDKROOT` at the default SDK plus its `CPATH`, `LIBRARY_PATH`, `MANPATH`) so every build keys the same whether it started from a shell, from `/usr/bin/python3` or from a launcher that inherited the shim's environment. An `SDKROOT` is the default SDK when it matches the versionless default path or when it resolves, links followed, to the very SDK xcrun picks (`MacOSX27.sdk` beside `MacOSX.sdk`); a deliberate other SDK and any non-shim value stay. Pure string and file-system rules read from the policy data (the native verb `repo cargo` applies the same data), no process per call.
 * @see ./🧬️schema/🔣️.json
 * @see ./🧪️tests/🟦️.ts */
export function normalizeCargoLaunchEnvironmentV1(environment:Readonly<Record<string,string|undefined>>,platform:string=process.platform):Readonly<Record<string,string|undefined>>{
 const sdk=environment.SDKROOT;
 if(platform!==policy.platform||sdk===undefined||sdk===""||!(defaultSdk(sdk)||(()=>{const real=resolved(sdk);return real!==undefined&&real===defaultSdkRealPathV1(environment);})()))return environment;
 const kept={...environment};
 delete kept.SDKROOT;
 for(const[name,exact]of Object.entries(policy.injected)){if(kept[name]===exact)delete kept[name];}
 for(const[name,separator]of Object.entries(policy.searchPaths)){const value=kept[name];if(value!==undefined&&injectedSearchPath(value,separator))delete kept[name];}
 return Object.freeze(kept);
}
