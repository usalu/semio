import {mkdir,writeFile} from "node:fs/promises";
import {cpus,loadavg,platform,totalmem} from "node:os";
import {dirname,resolve} from "node:path";
import {incrementalLanguageV1} from "../../../⌨️command/🟦️.ts";
import {PREVIEW_POLICY_V1,previewRenderV1,type PreviewReportV1} from "../🟦️.ts";
import {previewFilesV1,previewSpawnV1,runPreviewV1,type PreviewPortsV1} from "../🏃️runner/🟦️.ts";

const policy=PREVIEW_POLICY_V1,both=(english:string,german:string)=>`${english}\n${german}`;
type ScriptInvocationV1=import("../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts").ScriptInvocation;

/** 🍘️ The closed arguments of `repo bench preview`. */
export type PreviewArgumentsV1=Readonly<{project:string;files:Readonly<Record<string,string|undefined>>;scenarios:readonly string[]|"all";runs:number;root:string|undefined;file:string|undefined;json:boolean;language:"en"|"de"|undefined}>;

/** 🍙️ The option names `repo bench preview` accepts, so the operations catalogue can be checked against the parser. */
export function previewOptionNamesV1():{valued:readonly string[];plain:readonly string[];shared:readonly string[]}{return {valued:policy.options.valued,plain:policy.options.plain,shared:policy.options.shared};}

/** 🍚️ Reads the options after `bench preview`; every unknown or repeated option and a missing `--project` are refused in both languages. */
export function previewArgumentsV1(args:readonly string[]):PreviewArgumentsV1{
 const seen=new Set<string>(),values:Record<string,string>={},flags=new Set<string>(),valued=new Set([...policy.options.valued,...policy.options.shared.filter(name=>name!=="--json")]);
 for(let index=0;index<args.length;index++){
  const argument=args[index]!,cut=argument.indexOf("="),name=cut<0?argument:argument.slice(0,cut);
  if(seen.has(name))throw Error(both(`Repeated option: ${name}`,`Wiederholte Option: ${name}`));
  seen.add(name);
  if(valued.has(name)){const value=cut<0?args[++index]:argument.slice(cut+1);if(!value||value.startsWith("--"))throw Error(both(`Option ${name} needs a value`,`Option ${name} braucht einen Wert`));values[name]=value;}
  else if(name==="--json"&&cut<0)flags.add(name);
  else throw Error(both(`Unknown bench preview option: ${argument}`,`Unbekannte Option für bench preview: ${argument}`));
 }
 const language=values["--language"],picked=values["--scenarios"]?.split(",").filter(Boolean),runs=values["--runs"]===undefined?policy.defaultRuns:Number(values["--runs"]);
 if(values["--project"]===undefined)throw Error(both("Option --project <project:target> is required","Option --project <Projekt:Ziel> ist erforderlich"));
 if(language!==undefined&&language!=="en"&&language!=="de")throw Error(both(`Unknown language: ${language} (en|de)`,`Unbekannte Sprache: ${language} (en|de)`));
 if(values["--runs"]!==undefined&&(!/^[1-9][0-9]*$/u.test(values["--runs"])||runs>policy.maximumRuns))throw Error(both(`Runs must be a whole number from 1 to ${policy.maximumRuns}`,`Läufe müssen eine ganze Zahl von 1 bis ${policy.maximumRuns} sein`));
 return Object.freeze({project:values["--project"],files:Object.freeze({"--editor-file":values["--editor-file"],"--schema-file":values["--schema-file"]}),scenarios:picked===undefined||picked.includes("all")?"all":picked,runs,root:values["--root"],file:values["--file"],json:flags.has("--json"),language:language as "en"|"de"|undefined});
}

/** 🍛️ What `repo bench preview` needs from the host: printing, writing the report file, the environment, the checkout and the cycle's own ports. */
export type PreviewCommandPortsV1=Readonly<{write(line:string):void;writeText(path:string,text:string):Promise<void>;environment:Readonly<Record<string,string|undefined>>;root:string;executable:string;runs:PreviewPortsV1}>;

/** 🍜️ Runs `repo bench preview`: applies a scripted no-op edit to the editor file and to the shared schema file in a private overlay (never the live tree), builds the preview, and prints the median and slowest cycle with the time attributed to admission, compilation, linking, publication and test startup, as a table or JSON. */
export async function runPreviewCommandV1(args:readonly string[],ports:PreviewCommandPortsV1):Promise<PreviewReportV1>{
 const parsed=previewArgumentsV1(args),language=incrementalLanguageV1(parsed.language,ports.environment),report=await runPreviewV1({root:parsed.root===undefined?ports.root:resolve(parsed.root),executable:ports.executable,project:parsed.project,files:parsed.files,scenarios:parsed.scenarios,runs:parsed.runs,environment:ports.environment},ports.runs);
 if(parsed.file)await ports.writeText(parsed.file,JSON.stringify(report,null,2)+"\n");
 ports.write(parsed.json?JSON.stringify(report,null,2):previewRenderV1(report,language));
 return report;
}

/** 🍲️ Binds the command to the running build CLI: its invocation for progress and cancellation, this checkout as the place the edits are applied to, and real clocks and files. */
export async function previewCommandPortsV1(root:string,invocation:ScriptInvocationV1):Promise<PreviewCommandPortsV1>{
 const routing=await import("../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
 return Object.freeze({
  write:(line:string)=>{process.stdout.write(line+"\n");},
  writeText:async(path:string,text:string)=>{const target=resolve(path);await mkdir(dirname(target),{recursive:true});await writeFile(target,text);},
  environment:process.env,
  root,
  executable:process.execPath,
  runs:Object.freeze({
   ...previewFilesV1,
   spawn:previewSpawnV1,
   progress:(stage:string)=>routing.advanceScriptInvocation(invocation,"bench:preview:"+stage,"running"),
   check:()=>routing.checkScriptInvocation(invocation),
   clock:()=>new Date().toISOString(),
   host:()=>({cpus:Math.max(1,cpus().length),memoryMb:Math.round(totalmem()/1048576),loadPerCore:platform()==="win32"?null:Math.round((loadavg()[0]??0)/Math.max(1,cpus().length)*100)/100}),
   signal:invocation.control.signal
  })
 });
}

/** 🌝️ The entry `repo bench preview` is routed to: the arguments after `preview`. */
export async function runPreviewEntryV1(root:string,args:readonly string[],invocation:ScriptInvocationV1):Promise<void>{
 await runPreviewCommandV1(args,await previewCommandPortsV1(root,invocation));
}
