import {resolve} from "node:path";

type TemplateTaskV1=Readonly<{project:string;root:string;definition:Readonly<{execution:object}>}>;

/** 🧩️ Renders the declared command or output template using literal task values. */
export function renderBuildTaskTemplateV1(text:string,workspace:string,task:TemplateTaskV1,missing:(key:string)=>never,environment?:()=>Readonly<Record<string,string|undefined>>):string{
 return text.replace(/\{(?:workspaceRoot|projectRoot|projectName|options\.([^}]+))\}/gu,(token:string,key?:string)=>{
  if(token==="{workspaceRoot}")return workspace;
  if(token==="{projectRoot}")return resolve(workspace,task.root);
  if(token==="{projectName}")return task.project;
  if(key===undefined)return token;
  let value:unknown=task.definition.execution;
  for(const part of key.split("."))value=value&&typeof value==="object"?(value as Record<string,unknown>)[part]:undefined;
  if(value===undefined&&environment&&key.startsWith("env."))value=environment()[key.slice(4)];
  return typeof value==="string"||typeof value==="number"||typeof value==="boolean"?String(value):missing(key);
 });
}
