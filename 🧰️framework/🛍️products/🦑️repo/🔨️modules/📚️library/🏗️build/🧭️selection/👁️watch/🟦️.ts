import {resolve} from "node:path";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };
import type {ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {compileJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

const argumentsContract=compileJsonSchemaSubset(schema.definitions.Arguments),changesContract=compileJsonSchemaSubset(schema.definitions.Changes);
export const watchBuildChangeLimitsV1=Object.freeze({files:schema.definitions.Changes.properties.files.maxItems,path:schema.definitions.Changes.properties.files.items.maxLength});
export const maximumWatchBuildDescendantsV1=schema.definitions.Policy.const.maximumDescendants;
export type BuildWatchChangesV1=Readonly<{files:readonly string[];projects:readonly string[]}>;

const programContract=compileJsonSchemaSubset(schema.definitions.Program);

/** 🚦️ Requires a nonempty literal program after the first callback boundary. */
export function watchCallbackV1(args:readonly string[]):readonly string[]|undefined {
 const boundary=args.indexOf("--");
 if(boundary<0||programContract.validate(args[boundary+1]).length)return undefined;
 return args.slice(boundary+1);
}

/** 🌐️ Describes the public callback boundary in the selected build language. */
export function watchUsageV1(language:keyof typeof schema.definitions.Usage.const):string {
 return schema.definitions.Usage.const[language];
}


/** 🔌️ Owned child callback ports the composition root hands to the watcher so selection never imports the caller or its child runner. */
export interface BuildWatchChildPortV1 {
 readOwnedBuildInvocationV1(root:string,invocation:ScriptInvocation,args:readonly string[]):unknown;
 runOwnedBuildChildInvocationV1(root:string,args:readonly string[],parent:ScriptInvocation,phaseControl:ResourceLeaseControl,changes?:BuildWatchChangesV1):Promise<void>;
}

/** 👁️ Recognizes only the literal owned Repo entry among watch callback commands. */
export function watchBuildChildArgumentsV1(root:string,command:readonly string[]):string[]|undefined {
 if(argumentsContract.validate(command).length)throw Error("Bounded literal watch command required");
 if(command[0]!==schema.definitions.Policy.const.executable)return undefined;
 const selection=command[1],separate=selection==="--repo";
 let offset=1;
 if(separate||selection?.startsWith("--repo=")){
  const selected=separate?command[2]:selection.slice(7);
  if(!selected||selected.startsWith("-")||resolve(root,selected)!==resolve(root))return undefined;
  offset=separate?3:2;
 }
 const args=command.slice(offset);
 if(!args.length)throw Error("Owned watch callback selection required");
 return args;
}

/** 📨️ Encodes bounded source-event labels without granting process authority. */
export function buildWatchChangesEnvironmentV1(value:BuildWatchChangesV1):NodeJS.ProcessEnv {
 if(changesContract.validate(value).length)throw Error("Closed watch source changes required");
 return {SEMIO_BUILD_CHANGED_FILES:JSON.stringify(value.files),SEMIO_BUILD_CHANGED_PROJECTS:JSON.stringify(value.projects)};
}
