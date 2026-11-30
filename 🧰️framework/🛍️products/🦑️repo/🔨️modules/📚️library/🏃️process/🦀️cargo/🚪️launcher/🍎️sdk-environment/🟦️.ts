import policy from "./🔣️.json" with {type:"json"};

const defaultSdk=new RegExp(policy.defaultSdk,"u"),injected=Object.entries(policy.injected).map(([name,pattern])=>[name,new RegExp(pattern,"u")] as const);

/** 🍎️ Drops the variables the macOS xcrun shim injects (`SDKROOT` at the default SDK plus its `CPATH`, `LIBRARY_PATH`, `MANPATH`) so `repo cargo` keys the same from a shell and from `/usr/bin/python3`; a deliberate other `SDKROOT` and any non-shim value stay. Pure string rules, no process per call.
 * @see ./🧬️schema/🔣️.json
 * @see ./🧪️tests/🟦️.ts */
export function normalizeCargoLaunchEnvironmentV1(environment:Readonly<Record<string,string|undefined>>,platform:string=process.platform):Readonly<Record<string,string|undefined>>{
 const sdk=environment.SDKROOT;
 if(platform!==policy.platform||sdk===undefined||!defaultSdk.test(sdk))return environment;
 const kept={...environment};
 delete kept.SDKROOT;
 for(const[name,pattern]of injected){const value=kept[name];if(value!==undefined&&pattern.test(value))delete kept[name];}
 return Object.freeze(kept);
}
