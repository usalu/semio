import {isAbsolute,relative,resolve,sep} from "node:path";
import {realpathSync} from "node:fs";
import {bindBuildCommandV1,literalCommandTokensV1} from "../../📤️arguments/🟨️.mjs";

const inside=(root,path)=>{const part=relative(root,path);return part!==".."&&!part.startsWith(".."+sep)&&!isAbsolute(part);};
const same=(left,right)=>left.length===right.length&&left.every((value,index)=>value===right[index]);
const processDriver="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🧭️routing/📥️owner-command/📜️script.ts";

/** 🔏️ Admits a live execution root only for the authenticated held digest lane. */
export async function snapshotExecutionRootsV1(environment,root){
 const {snapshotReceiptOfV1}=await import("../🟦️.ts"),receipt=snapshotReceiptOfV1(environment);
 if(receipt?.mode!=="digest")return undefined;
 const {snapshotPlanRootsV1,snapshotReadHeldV1}=await import("../📌️read/🟦️.ts"),planned=await snapshotPlanRootsV1(environment,root);
 if(!planned.snapshot||planned.snapshot.digest!==receipt.digest||resolve(planned.snapshot.root)!==resolve(receipt.snapshotRoot)||!snapshotReadHeldV1(planned.snapshot,planned.root))return undefined;
 try{if(realpathSync(root)!==realpathSync(receipt.liveRoot)||realpathSync(planned.root)!==realpathSync(root))return undefined;}catch{return undefined;}
 return {live:planned.root,source:planned.snapshot.root};
}

/** 🎯️ Derives the live execution view of recognized owners and catalog paths from a held digest graph. */
export function projectSnapshotExecutionV1(graph,roots){
 if(!roots)return graph;
 const source=resolve(roots.source),live=resolve(roots.live);
 const projectPath=path=>isAbsolute(path)&&inside(source,resolve(path))?resolve(live,relative(source,path)).replaceAll("\\","/"):path;
 const projectNative=(execution,projectRoot)=>{
  const native=execution?.nativeOwnerCommand;
  if(native?.kind!=="native-owner-command"||typeof execution.command!=="string"||!Array.isArray(native.arguments))return execution;
  let tokens,bound;try{tokens=literalCommandTokensV1(execution.command);bound=bindBuildCommandV1([native.program,...native.arguments].map(JSON.stringify).join(" "),source,native.workingDirectory,projectRoot,[]);}catch{return execution;}
  const split=tokens.indexOf("--"),prefix=tokens.slice(0,split),child=tokens.slice(split+1);
  if(split<0||prefix.length!==8||prefix[0]!=="repo"||prefix[2]!=="native"||prefix[3]!=="owner-command"||prefix[4]!=="--manifest"||prefix[5]!==native.manifest||prefix[6]!=="--cwd"||prefix[7]!==native.workingDirectory||!same(child,[native.program,...native.arguments])||!bound.script)return execution;
  const launcher=/(?:^|[\\/])repo(?:\.exe)?$/u.test(native.program),bun=/(?:^|[\\/])bun(?:\.exe)?$/u.test(native.program);let script=bun&&native.arguments[0]==="run"?1:0;
  if(launcher)while(script<native.arguments.length){const value=native.arguments[script];if(value==="--watch"||value.startsWith("--cwd="))script++;else if(value==="--cwd")script+=2;else break;}
  if(native.arguments[script]!==bound.script.replaceAll("\\","/"))script=-1;
  if(script<0||!inside(source,resolve(bound.script)))return execution;
  const arguments_=[...native.arguments];arguments_[script]=projectPath(arguments_[script]);
  const workingDirectory=projectPath(native.workingDirectory),nextNative={...native,workingDirectory,arguments:arguments_};
  prefix[7]=workingDirectory;
  return {...execution,...typeof execution.cwd==="string"?{cwd:projectPath(execution.cwd)}:{},nativeOwnerCommand:nextNative,command:[...prefix,"--",native.program,...arguments_].map(JSON.stringify).join(" ")};
 };
 const projectProcess=(execution,projectRoot)=>{
  if(execution?.ownerArguments!==true||execution.nativeOwnerCommand!==undefined||typeof execution.command!=="string")return execution;
  let tokens;try{tokens=literalCommandTokensV1(execution.command);}catch{return execution;}
  if(tokens.length<8||tokens[0]!=="repo"||tokens[2]!=="owner-command"||tokens[3]!=="--cwd"||tokens[5]!=="--"||tokens[6]!=="repo")return execution;
  const driver=resolve(isAbsolute(tokens[1])?source:live,tokens[1]);if(driver!==resolve(source,processDriver)&&driver!==resolve(live,processDriver))return execution;
  let bound;try{bound=bindBuildCommandV1(tokens.slice(6).map(JSON.stringify).join(" "),source,tokens[4],projectRoot,[]);}catch{return execution;}
  if(!bound.script||tokens[7]!==bound.script.replaceAll("\\","/")||!inside(source,resolve(bound.script)))return execution;
  tokens[1]=projectPath(tokens[1]);tokens[4]=projectPath(tokens[4]);tokens[7]=projectPath(tokens[7]);
  return {...execution,...typeof execution.cwd==="string"?{cwd:projectPath(execution.cwd)}:{},command:tokens.map(JSON.stringify).join(" ")};
 };
 const projectExecution=(execution,projectRoot)=>{
  let result=projectProcess(projectNative(execution,projectRoot),projectRoot),env=result?.env,catalog=env?.SEMIO_PLUGIN_CATALOG;
  if(typeof catalog==="string"){const path=projectPath(catalog);if(path!==catalog)result={...result,env:{...env,SEMIO_PLUGIN_CATALOG:path}};}
  return result;
 };
 let changed=false;const projects=Object.fromEntries(Object.entries(graph.projects).map(([name,project])=>{
  let projectChanged=false;const targets=Object.fromEntries(Object.entries(project.targets).map(([key,target])=>{
   const execution=projectExecution(target.execution,project.root);let targetChanged=execution!==target.execution;
   const configurations=target.configurations&&Object.fromEntries(Object.entries(target.configurations).map(([id,configuration])=>{
    const overrides=configuration.execution??{},keys=["command","nativeOwnerCommand","cwd","env"].filter(key=>Object.hasOwn(overrides,key));if(!keys.length)return [id,configuration];
    const effective={...target.execution,...overrides},projected=projectExecution(effective,project.root);
    if(keys.every(key=>projected[key]===overrides[key]))return [id,configuration];targetChanged=true;return [id,{...configuration,execution:{...overrides,...Object.fromEntries(keys.map(key=>[key,projected[key]]))}}];
   }));
   if(!targetChanged)return [key,target];projectChanged=true;return [key,{...target,execution,...configurations?{configurations}:{}}];
  }));
  if(!projectChanged)return [name,project];changed=true;return [name,{...project,targets}];
 }));
 return changed?{...graph,projects}:graph;
}
