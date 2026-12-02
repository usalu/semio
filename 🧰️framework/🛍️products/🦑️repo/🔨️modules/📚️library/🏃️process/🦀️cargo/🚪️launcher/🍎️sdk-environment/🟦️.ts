import{realpathSync}from"node:fs";
import{join}from"node:path";
import policy from "./🔣️.json" with {type:"json"};

const defaultSdk=new RegExp(policy.defaultSdk,"u"),injected=Object.entries(policy.injected).map(([name,pattern])=>[name,new RegExp(pattern,"u")] as const);

const resolved=(path:string):string|undefined=>{try{return realpathSync(path);}catch{return undefined;}};

/** 🧭️ The versionless SDK directory xcrun picks by default, resolved to its real path: the developer directory is `DEVELOPER_DIR`, else the one `xcode-select` links, else the first of the policy that has an SDK; `undefined` when the host has none. No process is started.
 * @see ./🔣️.json */
export function defaultSdkRealPathV1(environment:Readonly<Record<string,string|undefined>>):string|undefined{
 const developer=environment.DEVELOPER_DIR||resolved(policy.selectionLink),directories=developer===undefined?policy.developerDirectories:[developer,...policy.developerDirectories];
 for(const directory of directories)for(const sdk of policy.sdkDirectories){const real=resolved(join(directory,sdk));if(real!==undefined)return real;}
 return undefined;
}

/** 🍎️ Drops the variables the macOS xcrun shim injects (`SDKROOT` at the default SDK plus its `CPATH`, `LIBRARY_PATH`, `MANPATH`) so every build keys the same whether it started from a shell, from `/usr/bin/python3` or from a launcher that inherited the shim's environment. An `SDKROOT` is the default SDK when it matches the versionless default path or when it resolves, links followed, to the very SDK xcrun picks (`MacOSX27.sdk` beside `MacOSX.sdk`); a deliberate other SDK and any non-shim value stay. Pure string and file-system rules, no process per call.
 * @see ./🧬️schema/🔣️.json
 * @see ./🧪️tests/🟦️.ts */
export function normalizeCargoLaunchEnvironmentV1(environment:Readonly<Record<string,string|undefined>>,platform:string=process.platform):Readonly<Record<string,string|undefined>>{
 const sdk=environment.SDKROOT;
 if(platform!==policy.platform||sdk===undefined||sdk===""||!(defaultSdk.test(sdk)||(()=>{const real=resolved(sdk);return real!==undefined&&real===defaultSdkRealPathV1(environment);})()))return environment;
 const kept={...environment};
 delete kept.SDKROOT;
 for(const[name,pattern]of injected){const value=kept[name];if(value!==undefined&&pattern.test(value))delete kept[name];}
 return Object.freeze(kept);
}
