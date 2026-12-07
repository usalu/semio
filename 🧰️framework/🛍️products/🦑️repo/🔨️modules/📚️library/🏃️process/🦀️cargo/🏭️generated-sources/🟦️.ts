import {lstatSync,readFileSync} from "node:fs";
import {dirname,isAbsolute,join,relative,resolve,sep} from "node:path";
import {manifestClosureV1} from "../../../⚡️caching/🦀️cargo/🧮️manifest-closure/🟦️.ts";
import {runRepositoryCommand} from "../../🎛️owned-execution/🟦️.ts";
import {nativeCommandPolicyV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/⏱️budget/🟦️.ts";
import {checkScriptInvocation,type ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {GeneratorContract} from "../../../🔍️discovery/📦️package-projection-contracts/🟦️.ts";

/** 🏭️ One owner script that regenerates the ignored Rust sources a compiled crate mounts. */
export type GeneratedSourceProducerV1=Readonly<{id:string;target:string;cwd:string;owner:string;args:readonly string[]}>;
type Contracts=Readonly<Record<string,GeneratorContract>>;
const posix=(path:string):string=>path.split(sep).join("/");
const argument=/^[^\s"'`$&|;<>\\]+$/u;

function physicalProducerPathV1(root:string,path:string,kind:"file"|"directory"):string{
 const segments=path.split("/");
 if(segments.some(part=>!part||part==="."||part===".."||/[:\\\0]/u.test(part)))throw Error("Generated source producer path escapes its declared owner");
 let current=root;
 if(!lstatSync(current).isDirectory())throw Error("Generated source producer root must be a physical directory");
 for(const [index,part] of segments.entries()){
  current=join(current,part);
  if(current.length>256)throw Error("Generated source producer path exceeds 256 characters: "+path);
  const stat=lstatSync(current),physical=index===segments.length-1&&kind==="file"?stat.isFile():stat.isDirectory();
  if(!physical)throw Error("Generated source producer requires a physical "+kind+": "+path);
 }
 return current;
}

/** 📜️ Reads the generator contracts of the repository taxonomy without validating the rest of it. */
export function readGeneratorContractsV1(workspaceRoot:string):Contracts{
 return (JSON.parse(readFileSync(join(workspaceRoot,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json"),"utf8")) as {generatorContracts:Contracts}).generatorContracts;
}

/** 🔎️ Resolves the `repo ./📜️script.ts <args>` command the owner project declares for the producer target of one contract. */
function producerV1(workspaceRoot:string,id:string,contract:GeneratorContract):GeneratedSourceProducerV1{
 const target=contract.target!,separator=target.lastIndexOf(":"),name=target.slice(separator+1),owner=contract.ownerPath!,project=JSON.parse(readFileSync(physicalProducerPathV1(resolve(workspaceRoot),owner+"/📋️project.json","file"),"utf8")) as {name:string;targets:Record<string,{executor?:string;options?:{cwd?:string;command?:string}}>};
 const declared=project.targets?.[name],tokens=declared?.options?.command?.split(" ")??[];
 if(project.name!==target.slice(0,separator)||declared?.executor!=="repo:script"||typeof declared.options?.cwd!=="string"||tokens[0]!=="repo"||!tokens[1]?.startsWith("./")||!/[.](?:ts|mjs|js)$/u.test(tokens[1])||!tokens.slice(1).every(token=>argument.test(token)))throw Error(`Generated source producer ${JSON.stringify(id)} needs a plain "repo ./<script> <args>" repo:script target: ${target}`);
 return Object.freeze({id,target,owner,cwd:declared.options.cwd,args:Object.freeze(tokens.slice(1))});
}

/** 🧭️ Selects the producers of every ingress-prepared contract whose native consumer lies in the local crate closure of the workspace of a manifest, since Cargo may compile any member; a manifest outside the repository selects none.
 * @see ../../../🔣️taxonomy.json `ingressPreparation` */
export function generatedSourceProducersV1(workspaceRoot:string,manifest:string,contracts:Contracts=readGeneratorContractsV1(workspaceRoot)):readonly GeneratedSourceProducerV1[]{
 const directory=posix(relative(workspaceRoot,dirname(manifest)));
 if(isAbsolute(directory)||directory===".."||directory.startsWith("../"))return[];
 const crates=new Set(manifestClosureV1(workspaceRoot,[directory],{scope:"workspace",tests:true}).crates.map(crate=>crate.directory));
 return Object.entries(contracts).filter(([,contract])=>contract.ingressPreparation===true&&contract.ownership==="owned"&&contract.nativeConsumers?.some(consumer=>crates.has(consumer))).map(([id,contract])=>producerV1(workspaceRoot,id,contract)).sort((left,right)=>left.id.localeCompare(right.id));
}

/** 🏗️ Runs the admitted checkout’s generated-source producers on the same Bun runtime and Original before Cargo reads their outputs. The graph already schedules these producers for a task child.
 * @see ../../../../../📓️build-guide.md */
export async function prepareGeneratedSourcesV1(invocation:ScriptInvocation,workspaceRoot:string,manifest:string,environment:Readonly<Record<string,string|undefined>>=process.env,contracts?:Contracts):Promise<readonly GeneratedSourceProducerV1[]>{
 if(environment.SEMIO_TASK_PROJECT!==undefined)return[];
 checkScriptInvocation(invocation);
 const root=resolve(workspaceRoot),producers=generatedSourceProducersV1(root,manifest,contracts);
 if(producers.length&&!process.versions.bun)throw Error("Generated source preparation requires the admitted Bun runtime");
 for(const producer of producers){
  checkScriptInvocation(invocation);
  if(producer.cwd!==producer.owner&&!producer.cwd.startsWith(producer.owner+"/"))throw Error("Generated source producer working directory escapes its declared owner");
  const cwd=physicalProducerPathV1(root,producer.cwd,"directory"),script=physicalProducerPathV1(cwd,producer.args[0]!.slice(2),"file");
  await runRepositoryCommand(invocation,process.execPath,[script,...producer.args.slice(1)],cwd,`generated-source:${producer.id}`,nativeCommandPolicyV1({maximumBytes:1048576,maximumLines:4096}),{env:{...environment,SEMIO_WORKSPACE_ROOT:root,REPO_ROOT:root,BUN_RUNTIME_TRANSPILER_CACHE_PATH:"0"}});
 }
 return producers;
}
