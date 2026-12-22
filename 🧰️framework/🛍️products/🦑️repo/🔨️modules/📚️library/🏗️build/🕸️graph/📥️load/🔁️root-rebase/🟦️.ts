import{literalCommandTokensV1}from"../../../📤️arguments/🟨️.mjs";

const record=(value:unknown):value is Record<string,any>=>value!==null&&typeof value==="object"&&!Array.isArray(value);
const slash=(value:string)=>value.replaceAll("\\","/");
function scriptPath(path:string,root:string,lanes:readonly string[]):string{
 const source=slash(path),current=slash(root).replace(/\/$/u,"");if(!source.endsWith("/📜️script.ts"))return path;
 for(const lane of lanes){const former=slash(lane).replace(/\/$/u,"");if(!former||former===current||!source.startsWith(former+"/"))continue;const suffix=source.slice(former.length);if(suffix.split("/").some(part=>part===".."||part==="."))return path;return current+suffix;}return path;
}
function commandScript(command:string,root:string,lanes:readonly string[]):string{
 let tokens:string[];try{tokens=literalCommandTokensV1(command);}catch{return command;}
 const outer=slash(tokens[1]??""),route=outer.endsWith("/🏃️process/🧭️routing/📥️owner-command/📜️script.ts")||outer==="🏃️process/🧭️routing/📥️owner-command/📜️script.ts",native=outer.endsWith("/⚡️caching/🦀️cargo/📜️script.ts")||outer==="⚡️caching/🦀️cargo/📜️script.ts";
 if(tokens[0]!=="repo"||!(route&&tokens[2]==="owner-command"||native&&tokens[2]==="native"&&tokens[3]==="owner-command"))return command;
 const separator=tokens.indexOf("--"),index=separator+2;if(separator<0||tokens[separator+1]!=="repo"||typeof tokens[index]!=="string")return command;const changed=scriptPath(tokens[index]!,root,lanes);if(changed===tokens[index])return command;
 const spans=[...command.matchAll(/"(?:\\.|[^"\\])*"|'[^']*'|[^\s]+/gu)];if(spans.length!==tokens.length)return command;const span=spans[index]!;return command.slice(0,span.index)+JSON.stringify(changed)+command.slice(span.index!+span[0].length);
}
function targets(value:unknown,root:string,lanes:readonly string[]):unknown{
 if(!record(value))return value;let changed:Record<string,any>|undefined;
 for(const [name,target] of Object.entries(value)){if(!record(target))continue;const key=record(target.options)?"options":record(target.execution)?"execution":undefined;if(!key)continue;const options=target[key];if(typeof options.command!=="string")continue;const command=commandScript(options.command,root,lanes);if(command===options.command)continue;let next={...options,command};const native=options.nativeOwnerCommand;if(record(native)&&native.kind==="native-owner-command"&&Array.isArray(native.arguments)&&typeof native.arguments[0]==="string"){const script=scriptPath(native.arguments[0],root,lanes);if(script!==native.arguments[0])next.nativeOwnerCommand={...native,arguments:[script,...native.arguments.slice(1)]};}changed??={...value};changed[name]={...target,[key]:next};}return changed??value;
}
/** 🔁️ Restores only declared owner script paths from an issued source lane. */
export function rebaseOwnerScriptsV1<T>(facts:T,root:string,lanes:readonly string[]):T{if(!lanes.length||!record(facts)||!record(facts.project))return facts;const next=targets(facts.project.targets,root,lanes);return next===facts.project.targets?facts:{...facts,project:{...facts.project,targets:next}};}
/** 🕸️ Restores owner scripts in validated graph project executions. */
export function rebaseGraphScriptsV1<T>(graph:T,root:string,lanes:readonly string[]):T{if(!lanes.length||!record(graph)||!record(graph.projects))return graph;let projects:Record<string,any>|undefined;for(const [name,project] of Object.entries(graph.projects)){if(!record(project))continue;const next=targets(project.targets,root,lanes);if(next!==project.targets){projects??={...graph.projects};projects[name]={...project,targets:next};}}return projects?{...graph,projects}:graph;}
