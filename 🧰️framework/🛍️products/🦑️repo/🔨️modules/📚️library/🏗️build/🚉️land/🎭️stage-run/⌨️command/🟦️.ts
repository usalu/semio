import {TEST_FILE_NOTHING_EXIT_V1} from "../../../🔬️test-file/⌨️command/🟦️.ts";
import {resolve} from "node:path";
import {resolveLanguageV1} from "../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import {writeDiagnosticLineV1,writeResultLineV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/📤️output/🟦️.ts";
import {isRepoErrorV1,renderRepoErrorV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";
import {STAGE_RUN_PROTOCOL_V1,stageTestV1,stageTypecheckV1,type StageRunCommandV1,type StageRunLanguageV1,type StageRunResultV1} from "../🟦️.ts";
import {stageLockBatchV1,stageLockV1} from "../🔒️lock/🟦️.ts";
import {landBrakeV1} from "../../🧯️brake/🟦️.ts";
import {stageCargoV1,type StageCargoPortsV1} from "../🦀️cargo/🟦️.ts";
import {stageQuickCheckV1} from "../⚡️quickcheck/🟦️.ts";
import {refuseStageRunV1,stageRunTextV1} from "../📖️texts/🟦️.ts";
import {landCancelV1} from "../../✂️child/🟦️.ts";
import {landTextV1} from "../../📖️texts/🟦️.ts";

/** 🔌️ What the command touches besides the checkout; tests replace them. */
export type StageCommandPortsV1=Readonly<{directory?:string;notice?:(line:string)=>void;run?:StageCargoPortsV1}>;

/** 🧮️ Reads `stage test|typecheck|lock|cargo|quickcheck <stage> [--store=<store>] [--configuration=<configuration>] [--resync] [--json] [--language en|de] [--] [<file>...]`; `--stale` belongs to `lock` alone. */
export function stageArgumentsV1(args:readonly string[]):Readonly<{command:StageRunCommandV1;stage:string;files:readonly string[];json:boolean;resync:boolean;stale?:true;batch?:true;online?:true;store?:string;configuration?:string;language?:StageRunLanguageV1}>{
 const words:string[]=[],files:string[]=[];let json=false,resync=false,stale=false,batch=false,online=false,language:string|undefined,store:string|undefined,configuration:string|undefined,tail=false;
 for(let index=0;index<args.length;index++){
  let argument=args[index]!;
  if(tail){files.push(argument);continue;}
  if(argument==="--"){tail=true;continue;}
  if(argument==="--json"){json=true;continue;}
  if(argument==="--resync"){resync=true;continue;}
  if(argument==="--stale"){stale=true;continue;}
  if(argument===STAGE_RUN_PROTOCOL_V1.lockBatchOption){batch=true;continue;}
  if(argument===STAGE_RUN_PROTOCOL_V1.lockOnlineOption){online=true;continue;}
  if(argument==="--language"||argument.startsWith("--language=")){
   const value=argument==="--language"?args[++index]:argument.slice(11);
   if(value===undefined)throw refuseStageRunV1("usage","option.value",{option:"--language"});
   language=value;continue;
  }
  for(const option of ["store","configuration"] as const)if(argument==="--"+option||argument.startsWith("--"+option+"=")){
   const value=argument==="--"+option?args[++index]:argument.slice(option.length+3);
   if(value===undefined)throw refuseStageRunV1("usage","option.value",{option:"--"+option});
   if(option==="store")store=value;else configuration=value;
   argument="";break;
  }
  if(argument==="")continue;
  if(argument.startsWith("--"))throw refuseStageRunV1("usage","option.unknown",{option:argument});
  if(words.length<2)words.push(argument);else files.push(argument);
 }
 if(language!==undefined&&language!=="en"&&language!=="de")throw refuseStageRunV1("usage","language.unknown",{value:language});
 const command=words[0] as StageRunCommandV1;
 if(words.length<2||!(STAGE_RUN_PROTOCOL_V1.commands as readonly string[]).includes(command))throw refuseStageRunV1("usage","usage");
 if(stale&&command!=="lock")throw refuseStageRunV1("usage","option.unknown",{option:"--stale"});
 if(online&&command!=="lock")throw refuseStageRunV1("usage","option.unknown",{option:STAGE_RUN_PROTOCOL_V1.lockOnlineOption});
 if(batch&&(command!=="lock"||files.length<2))throw refuseStageRunV1("usage","usage");
 return {command,stage:words[1]!,files,json,resync,...stale?{stale}:{},...batch?{batch}:{},...online?{online}:{},...store===undefined?{}:{store},...configuration===undefined?{}:{configuration},...language===undefined?{}:{language:language as StageRunLanguageV1}};
}

/** 🖨️ Renders a result: the lines of the gate and the verdict. */
export const renderStageResultV1=(result:StageRunResultV1,language:StageRunLanguageV1):string=>[...result.lines,...result.stages===undefined?[]:[stageRunTextV1(language,"lock.output-group"),...result.stages.map(path=>stageRunTextV1(language,"lock.output-stage",{path}))],stageRunTextV1(language,`verdict.${result.status}` as "verdict.passed",{command:result.command,seconds:result.seconds})].join("\n");

/** ▶️ Runs `repo stage test|typecheck|lock|cargo|quickcheck <stage>`; it keeps the class of its parent and only the compilers it spawns run in the build class (`🪜️priority`); Ctrl-C and SIGTERM cancel as a landing does (`landCancelV1`): the running test and its own process tree end (a process that left the tree is never signalled), a second signal or the grace ends the command at once. Exit code: 0 passed, 1 failed, 2 refused, 3 not verified, 4 a file showed nothing (its cases were all skipped) and nothing failed, 5 a banned file was not run, 130 cancelled. */
export async function runStageCliV1(root:string,args:readonly string[],environment:NodeJS.ProcessEnv,write:(line:string)=>void=writeResultLineV1,ports:StageCommandPortsV1={}):Promise<number>{
 const language=resolveLanguageV1(["en","de"] as const,args,environment).language as StageRunLanguageV1,notice=ports.notice??writeDiagnosticLineV1;
 const brake=landBrakeV1(root,environment);environment=brake.environment;
 try{
  const options=stageArgumentsV1(args),shown=options.language??language;
  const cancel=landCancelV1((key,values)=>notice(landTextV1(shown,key,values)));
  let result:StageRunResultV1;
  try{
   const request={root,directory:resolve(ports.directory??process.cwd(),options.stage),files:options.files,language:shown,environment,cwd:ports.directory??process.cwd(),notice,signal:cancel.signal,resync:options.resync,...options.stale?{stale:options.stale}:{},...options.online?{online:options.online}:{},...options.store===undefined?{}:{store:options.store},...options.configuration===undefined?{}:{configuration:options.configuration}};
   result=options.batch?await stageLockBatchV1({...request,files:[],inputs:options.files.map(path=>resolve(request.cwd,path))},ports.run):await ({test:stageTestV1,typecheck:stageTypecheckV1,lock:stageLockV1,cargo:stageCargoV1,quickcheck:(input:Parameters<typeof stageQuickCheckV1>[0])=>stageQuickCheckV1(input)})[options.command](request,ports.run);
  }finally{cancel.close();}
  write(options.json?JSON.stringify(result,null,2):renderStageResultV1(result,shown));
  return result.status==="passed"?0:result.status==="failed"?1:result.status==="unverified"?3:result.status==="banned"?5:result.status==="nothing"?TEST_FILE_NOTHING_EXIT_V1:130;
 }catch(error){
  if(!isRepoErrorV1(error))throw error;
  notice(renderRepoErrorV1(error,language));
  return error.code==="cancelled"?130:2;
 }finally{brake.release();}
}
