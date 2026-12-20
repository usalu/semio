import {isAbsolute,join,relative,sep,win32} from "node:path";
import {literalCommandTokensV1} from "../../../📤️arguments/🟨️.mjs";

const object=(value:unknown):value is Record<string,any>=>value!==null&&typeof value==="object"&&!Array.isArray(value);
const move=(path:unknown,root:string,lanes:readonly string[]):unknown=>{
 if(typeof path!=="string"||!path.endsWith("📜️script.ts"))return path;
 for(const lane of lanes){
  const api=/^[A-Za-z]:[\\/]/u.test(lane)?win32:{isAbsolute,join,relative,sep},part=api.relative(lane,path);
  if(part&&part!==".."&&!part.startsWith(".."+api.sep)&&!api.isAbsolute(part))return api.join(root,part).replaceAll("\\","/");
 }
 return path;
};

/** 🧭️ Restores only declared owner script paths under the current issued snapshot lane. */
export function rebaseOwnerScriptsV1(facts:unknown,root:string,lanes:readonly string[]):unknown{
 if(!lanes.length||!object(facts)||!object(facts.project)||!object(facts.project.targets))return facts;
 let changed=false;
 const targets=Object.fromEntries(Object.entries(facts.project.targets).map(([name,target])=>{
  if(!object(target))return[name,target];
  const key=object(target.options)?"options":object(target.execution)?"execution":undefined;if(key===undefined||typeof target[key].command!=="string")return[name,target];
  const options=target[key];let tokens:string[];
  try{tokens=literalCommandTokensV1(options.command);}catch{return[name,target];}
  const native=tokens[2]==="native"&&tokens[3]==="owner-command",owned=tokens[2]==="owner-command"||native,separator=tokens.indexOf("--",native?4:3),index=separator+2;
  const driver=native?"⚡️caching/🦀️cargo/📜️script.ts":"🏃️process/🧭️routing/📥️owner-command/📜️script.ts";
  if(tokens[0]!=="repo"||!owned||!tokens[1]?.replaceAll("\\","/").endsWith(driver)||separator<0||tokens[separator+1]!=="repo"||typeof tokens[index]!=="string")return[name,target];
  const next=move(tokens[index],root,lanes);
  if(next===tokens[index])return[name,target];
  const old=tokens[index],spans=[...options.command.matchAll(/"(?:\\.|[^"\\])*"|'[^']*'|[^\s]+/gu)],span=spans[index];
  if(spans.length!==tokens.length||span?.index===undefined)return[name,target];
  const command=options.command.slice(0,span.index)+JSON.stringify(next)+options.command.slice(span.index+span[0].length);
  let nativeOwnerCommand=options.nativeOwnerCommand;
  if(native&&object(nativeOwnerCommand)&&nativeOwnerCommand.kind==="native-owner-command"&&nativeOwnerCommand.program==="repo"&&Array.isArray(nativeOwnerCommand.arguments)&&nativeOwnerCommand.arguments[0]===old)nativeOwnerCommand={...nativeOwnerCommand,arguments:[next,...nativeOwnerCommand.arguments.slice(1)]};
  changed=true;
  return[name,{...target,[key]:{...options,command,...native?{nativeOwnerCommand}:{}}}];
 }));
 return changed?{...facts,project:{...facts.project,targets}}:facts;
}

/** 🗺️ Restores declared owner scripts in a validated graph before execution. */
export function rebaseGraphScriptsV1<T>(graph:T,root:string,lanes:readonly string[]):T{
 if(!lanes.length||!object(graph)||!object(graph.projects))return graph;
 let changed=false;const projects=Object.fromEntries(Object.entries(graph.projects).map(([name,project])=>{const wrapped={project},next=rebaseOwnerScriptsV1(wrapped,root,lanes) as typeof wrapped;if(next!==wrapped)changed=true;return[name,next.project];}));
 return changed?{...graph,projects} as T:graph;
}
