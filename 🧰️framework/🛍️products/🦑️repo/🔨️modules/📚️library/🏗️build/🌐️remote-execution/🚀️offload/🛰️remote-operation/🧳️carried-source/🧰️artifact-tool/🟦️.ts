import{existsSync,lstatSync,mkdirSync,readFileSync,readdirSync,rmSync}from"node:fs";
import{dirname,join}from"node:path";
import{fileURLToPath}from"node:url";
import{compileJsonSchemaSubset}from"../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import type{RemoteArtifactSourceV1}from"../../📦️artifacts/🟦️.ts";
import operation from"../../🧬️schema/🔣️.json"with{type:"json"};
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

/** 🧰️ One row of the closed table of tools a carried build may run on its artifact.
 * @see ./🧬️schema/🔣️.json */
export type CarriedToolV1=Readonly<{id:string;workspace?:string;package?:string;binary?:string;configuration?:string;parallelism?:string;script?:string;installed?:readonly string[];targets:readonly string[];arguments:readonly string[];files:readonly Readonly<{name:string;as:string;bytes:number}>[];observation?:Readonly<{as:string;bytes:number;seconds:number}>;digest:string}>;
/** 🗺️ What the runner is told: the row by id, the worker's own `repo`, the sent tree, its work folder and the one build of all components. */
export type CarriedToolPlanV1=Readonly<{version:1;tool:string;repo:string;tree:string;work:string;component:Readonly<{words:readonly string[];packages:readonly string[];target:string;configuration:string}>}>;
/** 👣️ The steps of a job with a tool, in their order. */
export type CarriedToolStepV1="source"|"component-build"|"component-artifact"|"tool-build"|"tool-run"|"tool-files";
/** 🚧️ The step that failed, with the status of its command. */
export type CarriedToolFailureV1=Readonly<{step:CarriedToolStepV1;exitCode:number;en:string;de:string}>;
/** 🧩️ One component of a job: the file the tool read, the digest the tool printed, why its compile was not observed, or the step that failed for it. */
export type CarriedToolComponentV1=Readonly<{package:string;component?:Readonly<{name:string;sha256:string;bytes:number;seconds:number}>;digest?:string;unobserved?:BothV1;failure?:CarriedToolFailureV1}>;
/** 🧾️ What the runner leaves for the worker: every component and the step that failed for the whole job. */
export type CarriedToolReportV1=Readonly<{version:1;tool:string;components:readonly CarriedToolComponentV1[];failure?:CarriedToolFailureV1}>;
type MessageV1=keyof typeof schema.messages.en;
/** 💬️ One text in English and German. */
export type BothV1=Readonly<{en:string;de:string}>;

/** 🚩️ The flag that names a tool of the table. */
export const CARRIED_TOOL_FLAG_V1=schema.flag;
/** 🗂️ The tools a carried build may run; nothing outside this table runs. */
export const CARRIED_TOOLS_V1:readonly CarriedToolV1[]=schema.tools as readonly CarriedToolV1[];
/** 📁️ The folders and the record of a work folder. */
export const carriedToolPathsV1=(work:string)=>({components:join(work,"components"),component:(name:string)=>join(work,"components",`${name}.wasm`),output:join(work,"output"),scratch:join(work,"scratch"),returned:(name:string)=>join(work,"returned",name),provenance:join(work,"provenance"),observed:(name:string)=>join(work,"observed",`${name}.json`),report:join(work,"report.json")});

const report=compileJsonSchemaSubset({$ref:"#/definitions/Report"},schema as never);

/** 📏️ How many components one job may describe: their files and the log of the job fit into one answer. Pure. */
export const carriedToolMostPackagesV1=(tool:CarriedToolV1):number=>Math.floor((operation.policy.limits.maximumArtifactFiles-1)/tool.files.length);

/** 🔎️ The row of an id, `undefined` for everything else. */
export const carriedToolV1=(id:unknown):CarriedToolV1|undefined=>CARRIED_TOOLS_V1.find(row=>row.id===id);

/** 💬️ One message in English and German. */
export function carriedToolTextV1(key:MessageV1,values:Readonly<Record<string,string|number>>={}):BothV1{
 const text=(language:"en"|"de")=>schema.messages[language][key].replace(/\{(\w+)\}/gu,(_,name:string)=>String(values[name]??""));
 return{en:text("en"),de:text("de")};
}

/** 👣️ The sentence that names the step which failed. */
export const carriedToolStepTextV1=(step:CarriedToolStepV1,detail:BothV1):BothV1=>({en:carriedToolTextV1("step",{step,detail:detail.en}).en,de:carriedToolTextV1("step",{step,detail:detail.de}).de});

/** 🛡️ Why the arguments of the operation `id` may not name a tool, as the spoken details of a refused argument; `undefined` when they name none or a fitting one. Pure; the requester and the worker ask the same function. */
export function carriedToolRefusalV1(values:Readonly<Record<string,unknown>>):Readonly<{en:{detail:string};de:{detail:string}}>|undefined{
 const id=values.artifactTool;
 if(id===undefined)return undefined;
 const tool=carriedToolV1(id),flag=CARRIED_TOOL_FLAG_V1,names=typeof values.packages==="string"?values.packages.split(","):[],maximum=tool===undefined?0:carriedToolMostPackagesV1(tool);
 const found:readonly[MessageV1,Record<string,string>]|undefined=tool===undefined?["unknown",{flag,tool:String(id).slice(0,100)}]:values.action!=="build"?["action",{flag}]:!tool.targets.includes(values.target as string)?["target",{flag,tool:tool.id,targets:tool.targets.join("|")}]:names.length===0||names.length>maximum||new Set(names).size!==names.length?["packages",{flag,maximum:String(maximum)}]:undefined;
 if(found===undefined)return undefined;
 const text=carriedToolTextV1(...found);
 return{en:{detail:text.en},de:{detail:text.de}};
}

/** 🧷️ The argument words of a tool with what this run puts in: its artifact, its empty output folder and, for a script, the program built, a folder for its own work and the installed programs by name. A name nobody filled is an error, never an argument. */
export const carriedToolArgumentsV1=(tool:CarriedToolV1,filled:Readonly<Record<string,string>>):readonly string[]=>tool.arguments.map(word=>word.replace(/\{([a-z-]+)\}/gu,(_,name:string)=>{const value=filled[name];if(value===undefined)throw Error(`{${name}}`);return value;}));

/** 🔎️ The program of the tool that the JSON report of its build names, `undefined` without one. */
export function carriedToolProgramV1(stdout:string,tool:CarriedToolV1):string|undefined{
 for(const line of stdout.split("\n")){
  if(!line.startsWith("{"))continue;
  try{const message=JSON.parse(line);if(message.reason==="compiler-artifact"&&message.target?.name===tool.binary&&typeof message.executable==="string")return message.executable;}catch{}
 }
 return undefined;
}

/** 🔏️ The digest a tool printed about its own result, `undefined` when it printed none. */
export const carriedToolDigestV1=(stdout:string,tool:CarriedToolV1):string|undefined=>new RegExp(tool.digest,"u").exec(stdout)?.[1];

/** 🛂️ Why the folder `directory` does not hold exactly the files of the row under `key` (the tool's own names, or the plain names they travel under): an entry the row does not name (a temporary file that stayed is one), a missing file, a link or folder, a file over its limit. */
export function carriedToolFilesProblemV1(directory:string,tool:CarriedToolV1,key:"name"|"as"):BothV1|undefined{
 const named=new Set(tool.files.map(file=>file[key])),present=new Set(readdirSync(directory));
 for(const name of [...present].sort())if(!named.has(name))return carriedToolTextV1("extra",{name});
 for(const file of tool.files){
  const name=file[key];
  if(!present.has(name))return carriedToolTextV1("missing",{name});
  const facts=lstatSync(join(directory,name));
  if(!facts.isFile())return carriedToolTextV1("link",{name});
  if(facts.size>file.bytes)return carriedToolTextV1("large",{name,bytes:facts.size,maximum:file.bytes});
 }
 return undefined;
}

/** 👷️ What a worker needs of a carried run that names a tool, `undefined` for every other run: the command line of the runner, and after its process ended by itself, green or red, the files of every finished component below `<package>/` with the observation of its compile when there is one, a demand for those of all of them, the report as result and the failed step on a fault. A job that is cancelled or runs out of time returns nothing. A stale record of an earlier job is removed first. */
export function carriedToolJobV1(input:Readonly<{values:Readonly<Record<string,unknown>>;tree:string;words:readonly string[];repo:string}>){
 const tool=carriedToolV1(input.values.artifactTool);
 if(tool===undefined)return undefined;
 const work=join(dirname(input.tree),"artifact-tool"),paths=carriedToolPathsV1(work),packages=String(input.values.packages).split(",");
 rmSync(work,{recursive:true,force:true});mkdirSync(work,{recursive:true});
 const plan:CarriedToolPlanV1={version:1,tool:tool.id,repo:input.repo,tree:input.tree,work,component:{words:input.words,packages,target:String(input.values.target),configuration:String(input.values.configuration)}};
 const read=():CarriedToolReportV1|undefined=>{try{const value=JSON.parse(readFileSync(paths.report,"utf8"));return report.validate(value).length===0?value as CarriedToolReportV1:undefined;}catch{return undefined;}};
 const problem=(name:string):BothV1|undefined=>existsSync(paths.returned(name))?carriedToolFilesProblemV1(paths.returned(name),tool,"as"):carriedToolTextV1("missing",{name:tool.files[0]!.as});
 return Object.freeze({
  argv:[process.execPath,fileURLToPath(new URL("./🏃️runner/🟦️.ts",import.meta.url)),JSON.stringify(plan)]as readonly string[],
  result:():CarriedToolReportV1|undefined=>read(),
  files():readonly RemoteArtifactSourceV1[]{
   return packages.filter(name=>problem(name)===undefined).flatMap(name=>[...tool.files.map(file=>({source:join(paths.returned(name),file.as),path:`${name}/${file.as}`})),...tool.observation!==undefined&&existsSync(paths.observed(name))?[{source:paths.observed(name),path:`${name}/${tool.observation.as}`}]:[]]);
  },
  demand():void{
   const bad=packages.filter(name=>problem(name)!==undefined);
   if(bad.length>0)throw Error(carriedToolTextV1("components",{count:bad.length,total:packages.length,package:bad[0]!,detail:carriedToolStepTextV1("tool-files",problem(bad[0]!)!).en}).en);
  },
  fault<T extends Readonly<{en:string;de:string}>>(fault:T):T{
   const record=read(),parts=record?.components.filter(row=>row.failure!==undefined)??[],failure=record?.failure??parts[0]?.failure;
   if(record===undefined||failure===undefined)return fault;
   const step=carriedToolStepTextV1(failure.step,failure),part=(language:"en"|"de")=>carriedToolTextV1("components",{count:parts.length,total:record.components.length,package:parts[0]!.package,detail:step[language]})[language],said=record.failure!==undefined?step:{en:part("en"),de:part("de")};
   return{...fault,en:`${said.en}. ${fault.en}`,de:`${said.de}. ${fault.de}`};
  },
 });
}
