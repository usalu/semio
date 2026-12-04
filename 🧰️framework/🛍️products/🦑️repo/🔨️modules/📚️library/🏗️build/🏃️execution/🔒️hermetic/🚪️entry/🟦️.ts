import {repositoryScriptProvidersV1} from "../../../../🏃️process/🔌️providers/🟦️.ts";
import {SCRIPT_PROVIDERS_ENV,readScriptProviderMapV1,writeScriptProviderMapV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔌️providers/🟦️.ts";
import {createScriptProcessEnvelope,scriptProcessEnvironment} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

/** 🚪️ What the runner hands the entry: the isolated workspace, the framework ports whose implementation the class replaces, the time bound of the original process and the build mode. */
export interface HermeticEntryOptionsV1{readonly workspace:string;readonly providers:Readonly<Record<string,string>>;readonly maximumElapsedMilliseconds:number;readonly buildMode:string}

/** 🎬️ Issues, inside a hermetic action, the original process authority a repository script receives from its caller: the repository provider designation with the class replacements (workspace-relative, resolved by the child against the implementation root it runs from), and a fresh original envelope bounded in time whose only capability is the isolated workspace; scripts that need native build authority refuse loudly. The runner overlays the returned values on its strict environment. Owner of the wire formats: [providers](../../../../🏃️process/🔌️providers/🟦️.ts) and the routing envelope. */
export function hermeticEnvironmentV1(options:HermeticEntryOptionsV1):Record<string,string>{
 const environment:Record<string,string|undefined>={};
 environment[SCRIPT_PROVIDERS_ENV]=writeScriptProviderMapV1({...readScriptProviderMapV1({[SCRIPT_PROVIDERS_ENV]:writeScriptProviderMapV1(repositoryScriptProvidersV1())}).providers,...options.providers});
 const envelope=createScriptProcessEnvelope({version:1,owner:"bazel:hermetic",maximumElapsedMilliseconds:options.maximumElapsedMilliseconds} as never,{tool:"bazel",workspaceRoot:options.workspace,arguments:["repo"],selection:["repo"],buildMode:options.buildMode,launches:[["repo"]]},Date.now());
 return Object.fromEntries(Object.entries(scriptProcessEnvironment(envelope,environment)).filter((entry):entry is [string,string]=>entry[1]!==undefined));
}
