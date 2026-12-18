import {readdirSync} from "node:fs";
import {join} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

/** 📂️ The rules of the stages that declare `sourceRoots`, as `SourceRootInputs` in the readiness schema. */
export const READY_SOURCE_ROOT_POLICY_V1=schema.definitions.SourceRootInputs.const;

/** 📂️ The root-relative paths of every regular file below the declared roots, sorted, without the skipped directories and without the files and directories whose name starts with a skipped prefix (the tests); a root that does not exist lists nothing and a link is never followed. A stage that lists them as inputs reruns after a landing that changed any of them. @see ../🟦️.ts */
export function readySourceRootPathsV1(root:string,roots:readonly string[],policy:typeof READY_SOURCE_ROOT_POLICY_V1=READY_SOURCE_ROOT_POLICY_V1):readonly string[]{
 const found:string[]=[],skip=new Set<string>(policy.skipDirectories);
 const walk=(path:string):void=>{
  let entries;
  try{entries=readdirSync(join(root,...path.split("/")),{withFileTypes:true});}catch{return;}
  for(const entry of entries){
   if(policy.skipPrefixes.some(prefix=>entry.name.startsWith(prefix)))continue;
   const next=`${path}/${entry.name}`;
   if(entry.isDirectory()){if(!skip.has(entry.name))walk(next);}else if(entry.isFile())found.push(next);
  }
 };
 for(const base of roots)walk(base);
 return Object.freeze(found.sort());
}
