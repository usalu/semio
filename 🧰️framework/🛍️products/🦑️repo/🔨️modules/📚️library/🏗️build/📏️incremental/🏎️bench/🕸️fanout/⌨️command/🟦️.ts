import {mkdir,readFile,writeFile} from "node:fs/promises";
import {dirname,resolve} from "node:path";
import {incrementalLanguageV1} from "../../../⌨️command/🟦️.ts";
import {FANOUT_POLICY_V1,fanOutRenderV1,type FanOutReportV1} from "../🟦️.ts";
import {fanOutSpawnV1,runFanOutV1,type FanOutPortsV1} from "../🏃️runner/🟦️.ts";

const policy=FANOUT_POLICY_V1,both=(english:string,german:string)=>`${english}\n${german}`,script="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/📜️script.ts";
type ScriptInvocationV1=import("../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts").ScriptInvocation;

/** 🍘️ The closed arguments of `repo bench fanout`. */
export type FanOutArgumentsV1=Readonly<{crate:string;metadata:string|undefined;root:string|undefined;file:string|undefined;json:boolean;language:"en"|"de"|undefined}>;

/** 🍙️ The option names `repo bench fanout` accepts, so the operations catalogue can be checked against the parser. */
export function fanOutOptionNamesV1():{valued:readonly string[];plain:readonly string[];shared:readonly string[]}{return {valued:policy.options.valued,plain:policy.options.plain,shared:policy.options.shared};}

/** 🍚️ Reads the options after `bench fanout`; every unknown or repeated option and a missing `--crate` are refused in both languages. */
export function fanOutArgumentsV1(args:readonly string[]):FanOutArgumentsV1{
 const seen=new Set<string>(),values:Record<string,string>={},flags=new Set<string>(),valued=new Set([...policy.options.valued,...policy.options.shared.filter(name=>name!=="--json")]);
 for(let index=0;index<args.length;index++){
  const argument=args[index]!,cut=argument.indexOf("="),name=cut<0?argument:argument.slice(0,cut);
  if(seen.has(name))throw Error(both(`Repeated option: ${name}`,`Wiederholte Option: ${name}`));
  seen.add(name);
  if(valued.has(name)){const value=cut<0?args[++index]:argument.slice(cut+1);if(!value||value.startsWith("--"))throw Error(both(`Option ${name} needs a value`,`Option ${name} braucht einen Wert`));values[name]=value;}
  else if(name==="--json"&&cut<0)flags.add(name);
  else throw Error(both(`Unknown bench fanout option: ${argument}`,`Unbekannte Option für bench fanout: ${argument}`));
 }
 const language=values["--language"];
 if(values["--crate"]===undefined)throw Error(both("Option --crate <name> is required","Option --crate <Name> ist erforderlich"));
 if(language!==undefined&&language!=="en"&&language!=="de")throw Error(both(`Unknown language: ${language} (en|de)`,`Unbekannte Sprache: ${language} (en|de)`));
 return Object.freeze({crate:values["--crate"],metadata:values["--metadata"],root:values["--root"],file:values["--file"],json:flags.has("--json"),language:language as "en"|"de"|undefined});
}

/** 🍛️ What `repo bench fanout` needs from the host: printing, writing the report file, the environment, reading a metadata file and the report's own ports. */
export type FanOutCommandPortsV1=Readonly<{write(line:string):void;writeText(path:string,text:string):Promise<void>;readText(path:string):Promise<string>;environment:Readonly<Record<string,string|undefined>>;root:string;runs:Omit<FanOutPortsV1,"metadata">&Readonly<{cargo(signal:AbortSignal):Promise<string>}>}>;

/** 🍜️ Runs `repo bench fanout`: lists the workspace crates and binaries that rebuild when the named crate changes, with the shared hubs highlighted, from a metadata file or `cargo metadata` (static, nothing is built). */
export async function runFanOutCommandV1(args:readonly string[],ports:FanOutCommandPortsV1):Promise<FanOutReportV1>{
 const parsed=fanOutArgumentsV1(args),language=incrementalLanguageV1(parsed.language,ports.environment),{cargo,...rest}=ports.runs;
 const report=await runFanOutV1(parsed.crate,{...rest,metadata:parsed.metadata===undefined?cargo:()=>ports.readText(resolve(parsed.metadata!))});
 if(parsed.file)await ports.writeText(parsed.file,JSON.stringify(report,null,2)+"\n");
 ports.write(parsed.json?JSON.stringify(report,null,2):fanOutRenderV1(report,language));
 return report;
}

/** 🍲️ Binds the command to the running build CLI: its invocation for progress and cancellation and this checkout as the place `cargo metadata` runs. */
export async function fanOutCommandPortsV1(root:string,invocation:ScriptInvocationV1):Promise<FanOutCommandPortsV1>{
 const routing=await import("../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
 return Object.freeze({
  write:(line:string)=>{process.stdout.write(line+"\n");},
  writeText:async(path:string,text:string)=>{const target=resolve(path);await mkdir(dirname(target),{recursive:true});await writeFile(target,text);},
  readText:(path:string)=>readFile(path,"utf8"),
  environment:process.env,
  root,
  runs:Object.freeze({
   cargo:(signal:AbortSignal)=>fanOutSpawnV1(process.execPath,script,root,process.env,signal),
   progress:(stage:string)=>routing.advanceScriptInvocation(invocation,"bench:fanout:"+stage,"running"),
   check:()=>routing.checkScriptInvocation(invocation),
   signal:invocation.control.signal
  })
 });
}

/** 🌝️ The entry `repo bench fanout` is routed to: the arguments after `fanout`. */
export async function runFanOutEntryV1(root:string,args:readonly string[],invocation:ScriptInvocationV1):Promise<void>{
 await runFanOutCommandV1(args,await fanOutCommandPortsV1(root,invocation));
}
