import type {BuildMode} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const authored=schema.definitions.Configuration.const;

/** 🧾️ One admitted ad-hoc Cargo command: its explicit store, build configuration, core share and closed subcommand class. */
export type RepositoryCargoLaunchV1=Readonly<{version:1;store:"shared"|"isolated";configuration:BuildMode;parallelism:number|"planned";kind:"compile"|"resolve"|"lock";freshLane?:true;cargo:readonly string[]}>;
/** 📐️ The authored launcher policy. */
export type RepositoryCargoLaunchPolicyV1=Readonly<Omit<typeof authored,"isolatedLifetimeMode"|"isolatedSweepMode">&{isolatedLifetimeMode:"shared";isolatedSweepMode:"exclusive"}>;

/** 🛂️ Validates one value against a named launcher schema definition. */
export function admitRepositoryCargoLaunchV1<T>(definition:keyof typeof schema.definitions,value:unknown):T{const errors=validateJsonSchemaSubset(schema.definitions[definition],value,schema);if(errors.length)throw Error(`Invalid repository Cargo launch ${definition}: ${errors.join("; ")}`);return value as T;}

/** 📜️ The schema-admitted launcher policy. */
export const REPOSITORY_CARGO_LAUNCH_POLICY_V1=Object.freeze(admitRepositoryCargoLaunchV1<RepositoryCargoLaunchPolicyV1>("Policy",authored));
const policy=REPOSITORY_CARGO_LAUNCH_POLICY_V1;

/** 🧭️ Parses `--store=shared|isolated --configuration=prototype|release [--parallelism=<cores>] [--fresh-lane] -- <subcommand> <args…>` without consuming any Cargo argument. `--fresh-lane` (shared store only) runs the call in a lane that is born for it and removed after it: a cold Cargo target with nothing carried over, so a probe measures cold, local-hit and remote-hit honestly; an isolated store is fresh by itself.
 * @see ../🧬️schema/🔣️.json */
export function readRepositoryCargoLaunchV1(argv:readonly string[],environment:Readonly<Record<string,string|undefined>>):RepositoryCargoLaunchV1{
 const messages=schema.definitions.ArgumentDiagnostics.const;
 const refuse=(key:keyof typeof messages,values:Readonly<Record<string,string>>={})=>Error((["en","de"] as const).map(language=>messages[key][language].replace(/\{([a-z]+)\}/gu,(field,name:string)=>values[name]??field)).join(" / "));
 const delimiter=argv.indexOf(policy.delimiter);if(delimiter<0)throw refuse("missingDelimiter");
 const all=argv.slice(0,delimiter),flagged=all.filter(argument=>argument===policy.options.freshLane).length,head=all.filter(argument=>argument!==policy.options.freshLane),cargo=argv.slice(delimiter+1),selected=new Map<string,string>(),names=Object.values(policy.options).filter(name=>name!==policy.options.freshLane);
 if(flagged>1)throw refuse("repeatedFreshLane");
 for(let index=0;index<head.length;index++){const argument=head[index]!,name=names.find(option=>argument===option||argument.startsWith(option+"="));if(!name||selected.has(name))throw refuse("unknownOption",{option:argument});const value=argument===name?head[++index]:argument.slice(name.length+1);if(!value||value.startsWith("-"))throw refuse("missingValue",{option:name});selected.set(name,value);}
 const store=selected.get(policy.options.store),configuration=selected.get(policy.options.configuration),parallelism=selected.get(policy.options.parallelism);
 if(store===undefined||configuration===undefined)throw refuse("missingOptions",{stores:policy.stores.join("|"),configurations:policy.configurations.join("|")});
 if(environment.SEMIO_BUILD_MODE!==undefined&&environment.SEMIO_BUILD_MODE!==configuration)throw refuse("conflictingConfiguration");
 if(flagged===1&&store!=="shared")throw refuse("isolatedFreshLane");
 if(parallelism!==undefined&&!/^[1-9][0-9]{0,3}$/u.test(parallelism))throw refuse("invalidParallelism");
 const kinds=Object.keys(policy.subcommands) as RepositoryCargoLaunchV1["kind"][],kind=kinds.find(key=>policy.subcommands[key].includes(cargo[0]??""));
 if(!kind)throw refuse("unknownSubcommand",{subcommands:kinds.flatMap(key=>policy.subcommands[key]).join(", ")});
 if(cargo.length>policy.maximumArguments||cargo.some(argument=>argument.length>policy.maximumArgumentLength||argument.includes("\0")))throw refuse("argumentBounds");
 return Object.freeze(admitRepositoryCargoLaunchV1<RepositoryCargoLaunchV1>("Request",{version:1,store,configuration,parallelism:parallelism===undefined?policy.parallelism:Number(parallelism),kind,...flagged===1?{freshLane:true}:{},cargo:Object.freeze([...cargo])}));
}

