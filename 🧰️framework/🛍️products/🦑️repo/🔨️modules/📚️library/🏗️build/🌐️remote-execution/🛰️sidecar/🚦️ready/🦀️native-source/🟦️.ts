import {readdirSync,readFileSync,statSync} from "node:fs";
import {join,posix} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

/** 🦀️ The sources the native `repo` command is compiled from, as declared by `NativeSourceInputs` in the readiness schema. */
export const READY_NATIVE_SOURCE_POLICY_V1=schema.definitions.NativeSourceInputs.const;

/** 🦀️ The root-relative paths of the Rust sources, manifests, lock files and embedded schema and text data below the declared roots, sorted; a root that does not exist lists nothing and only regular files count, so a link is never followed. A stage that lists them as inputs reruns `repo run repo-mcp:install` after a landing that changed any of them, so an installed native binary never stays behind the tree for a reason the readiness digest cannot see. @see ../🟦️.ts */
export function readyNativeSourcePathsV1(root:string,policy:typeof READY_NATIVE_SOURCE_POLICY_V1=READY_NATIVE_SOURCE_POLICY_V1):readonly string[]{
 const found:string[]=[],skip=new Set<string>(policy.skipDirectories),names=new Set<string>(policy.names),data=new Set<string>(policy.dataDirectories);
 const walk=(path:string,inData:boolean):void=>{
  let entries;
  try{entries=readdirSync(join(root,...path.split("/")),{withFileTypes:true});}catch{return;}
  for(const entry of entries){
   const next=`${path}/${entry.name}`;
   if(entry.isDirectory()){if(!skip.has(entry.name))walk(next,inData||data.has(entry.name));continue;}
   if(!entry.isFile())continue;
   if(policy.suffixes.some(suffix=>entry.name.endsWith(suffix))||names.has(entry.name)||inData&&entry.name.endsWith(policy.dataSuffix)){
    found.push(next);
   }
  }
 };
 for(const base of policy.roots)walk(base,false);
 const embedded=new RegExp(`\\b(?:${policy.embeddingMacros.join("|")})!\\s*\\(\\s*"([^"\\\\]+)"`,"gu"),have=new Set(found);
 for(const source of [...found])if(source.endsWith(".rs")){
  let text;
  try{text=readFileSync(join(root,...source.split("/")),"utf8");}catch{continue;}
  if(!text.includes("!"))continue;
  for(const match of text.matchAll(embedded)){
   const target=posix.normalize(posix.join(posix.dirname(source),match[1]!));
   if(target.startsWith("..")||have.has(target))continue;
   try{if(statSync(join(root,...target.split("/"))).isFile()){have.add(target);found.push(target);}}catch{}
  }
 }
 const listed=new Set(readdirSync(root));
 for(const file of policy.files)if(listed.has(file))found.push(file);
 return Object.freeze(found.sort());
}
