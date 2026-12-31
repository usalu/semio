/** 🧱️ Writes, for one part of a file list, the compiler configurations exactly as the light type check writes them, into a private cache folder. usage (from the root judged): bun types-kept-config.ts <tool mirror> <file list> <files per part> <part> <cache folder> */
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {join} from "node:path";
const [tool,list,per,at,cache]=process.argv.slice(2) as [string,string,string,string,string],root=process.cwd();
const side=await import(join(tool,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/🟦️.ts"));
const files=readFileSync(list,"utf8").split("\n").filter(Boolean).slice((Number(at)-1)*Number(per),Number(at)*Number(per)).filter(file=>existsSync(join(root,file)));
const groups=new Map<string,{project:{id:string;tsconfig:string};files:string[]}>();
for(const file of files){const project=side.typecheckProjectOfV1(file);(groups.get(project.id)??groups.set(project.id,{project,files:[]}).get(project.id)!).files.push(file);}
mkdirSync(cache,{recursive:true});
for(const {project,files:held} of groups.values()){writeFileSync(join(cache,project.id+".json"),side.typecheckConfigurationV1(root,project,held,cache).replace(/"tsBuildInfoFile": "[^"]*"/u,()=>'"tsBuildInfoFile": '+JSON.stringify(join(cache,project.id+".tsbuildinfo"))));console.log(project.id,held.length);}
