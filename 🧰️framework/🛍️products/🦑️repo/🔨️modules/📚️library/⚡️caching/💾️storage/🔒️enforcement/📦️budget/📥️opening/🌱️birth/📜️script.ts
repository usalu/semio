import {BundleScript,ScriptRouter,createIssuedResourceControlV1,receiveScriptProcessInvocation,runScriptMain} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {isMainModuleV1} from "../../../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🏁️main/🟦️.ts";
import {birthFolderPartitionV1,folderBirthTextV1,type FolderPartitionIdV1} from "./🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🎯️ Reads `rust --capacity=<whole GiB>` and nothing else. */
export function readFolderBirthArgumentsV1(args:readonly string[]):Readonly<{partition:FolderPartitionIdV1;capacityBytes:number}>{
 const size=/^--capacity=([1-9][0-9]{0,3})$/u.exec(args[1]??"");
 if(args.length!==2||!schema.definitions.Partition.enum.includes(args[0]!)||size===null)throw Error(folderBirthTextV1("syntax"));
 return Object.freeze({partition:args[0] as FolderPartitionIdV1,capacityBytes:Number(size[1])*1073741824});
}
/** 🌱️ `repo ./📜️script.ts birth rust --capacity=48`: bears the empty partition of this checkout as a folder. */
class FolderBirthScript extends BundleScript{async run(args:string[]):Promise<void>{
 const request=readFolderBirthArgumentsV1(args),outcome=await birthFolderPartitionV1(this.repoRoot,request.partition,request.capacityBytes,createIssuedResourceControlV1(this.invocation,"cache:birth-"+request.partition,schema.definitions.Policy.const.maximumMilliseconds));
 console.error(folderBirthTextV1("born",{partition:outcome.partition,capacity:outcome.capacityBytes/1073741824}));console.log(JSON.stringify(outcome));
}}
const router=new ScriptRouter(import.meta.dirname).register("birth",FolderBirthScript);
if(isMainModuleV1(import.meta.url))await receiveScriptProcessInvocation(process.env,invocation=>runScriptMain(router,{invocation}));
