import {realpathSync,statSync} from "node:fs";
import {isAbsolute,posix,relative,resolve,sep} from "node:path";
import {runtimeWhichV1} from "../../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🚀️process/🟦️.ts";
import type {BuildTaskV1} from "../../../../🧮️task-model/🟦️.ts";
import {readRustUnitLaunchV1,rustUnitLaunchProtocolV1} from "../../../../../⚡️caching/🦀️cargo/📦️units/🚪️launch/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const contract=schema.definitions.Command, literal=new RegExp(contract.pattern,"u");
export const NATIVE_REPO_TASK_EXECUTABLE_V1=schema.definitions.Protocol.const.environment;

/** 🔤️ Reads the literal subset of an authored Repo source command. */
export function literalRepoTaskArgumentsV1(command:string):readonly string[]|undefined{
 return command.length<=contract.maxLength&&literal.test(command)?command.split(" ").slice(1):undefined;
}

const inside=(root:string,path:string)=>{const rest=relative(root,path);return rest!==""&&rest!==".."&&!rest.startsWith(".."+sep)&&!isAbsolute(rest);};
const regularInside=(root:string,path:string)=>{const physical=realpathSync.native(path);return inside(root,physical)&&statSync(physical).isFile();};

type RustUnitTaskMetadata=Readonly<{version?:number;id?:string;digest?:string;mode?:string;output?:string}>;

function rustUnitCommand(workspace:string,cwd:string,task:BuildTaskV1,environment:NodeJS.ProcessEnv,unit:RustUnitTaskMetadata,command:string){
 const parsed=readRustUnitLaunchV1(command);
 if(!parsed||unit.version!==1||unit.id!==parsed.launch.unit||task.project!==rustUnitLaunchProtocolV1.projectPrefix+unit.id
   ||task.target!==rustUnitLaunchProtocolV1.target||task.definition.execution.forwardAllArgs!==false||cwd!==workspace
   ||!unit.digest||!/^[a-f0-9]{64}$/u.test(unit.digest)||unit.digest!==environment.SEMIO_RUST_UNIT_DIGEST
   ||!unit.output||unit.output!==environment.SEMIO_RUST_UNIT_OUTPUT||!unit.mode||unit.mode!==environment.SEMIO_BUILD_MODE)return undefined;
 const directory=posix.dirname(parsed.launch.descriptor);
 if(directory!==task.root||!/^[a-f0-9]{64}$/u.test(posix.basename(directory)))return undefined;
 return parsed;
}

/** 🪜️ Resolves the exact native Repo gate the issued task's existing shell would select. */
export function nativeRepoTaskLaunchV1(workspace:string,cwd:string,task:BuildTaskV1,environment:NodeJS.ProcessEnv,forwarded:readonly string[]):Readonly<{command:string;args:readonly string[];profile:string}>|undefined{
 const execution=task.definition.execution,metadata=(task.definition.metadata as {semio?:{execution?:{version?:number;kind?:string;scope?:string};rustUnit?:RustUnitTaskMetadata}}|undefined)?.semio;
 if(task.definition.continuous||execution.kind!=="command"||execution.nativeOwnerCommand!==undefined||execution.readyWhen!==undefined
    ||execution.commands!==undefined||execution.program!==undefined||metadata?.execution?.kind==="orchestration"||typeof execution.command!=="string")return undefined;
 const bound=process.env[NATIVE_REPO_TASK_EXECUTABLE_V1];
 if(!bound||!isAbsolute(bound))return undefined;
 const unit=metadata?.rustUnit&&!forwarded.length&&metadata.execution?.version===1&&metadata.execution.kind==="native"&&metadata.execution.scope==="production"
   ?rustUnitCommand(workspace,cwd,task,environment,metadata.rustUnit,execution.command):undefined;
 const argv=metadata?.rustUnit?unit?.argv:literalRepoTaskArgumentsV1(execution.command);
 if(!argv)return undefined;
 const paths=Object.entries(environment).filter(([name])=>process.platform==="win32"?name.toUpperCase()==="PATH":name==="PATH");
 const path=paths.length===1?paths[0]?.[1]:undefined;
 if(!path)return undefined;
 try{
  const found=runtimeWhichV1("repo",{cwd,PATH:path});
  if(!found)return undefined;
  const actual=realpathSync.native(bound);
  if(realpathSync.native(found)!==actual)return undefined;
  const root=realpathSync.native(workspace);
  if(!regularInside(root,resolve(cwd,argv[0]!))||unit&&!regularInside(root,resolve(cwd,unit.launch.descriptor)))return undefined;
  return {command:actual,args:[...argv,...forwarded],profile:unit?"native-rust-unit":"native"};
 }catch{return undefined;}
}
