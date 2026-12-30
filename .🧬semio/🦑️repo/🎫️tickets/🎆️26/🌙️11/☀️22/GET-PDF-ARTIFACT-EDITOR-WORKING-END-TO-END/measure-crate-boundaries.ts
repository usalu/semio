/** 🚧️ Measures every workspace member and path dependency against its source boundary: lists those over it and those above 97 percent. */
import {readFileSync} from "node:fs";
import {dirname,join,relative,resolve} from "node:path";
import {limitsMeasureCrateV1,limitsReadCrateV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts";

const root=resolve(import.meta.dir,"../../../../../../.."),toml=(path:string)=>Bun.TOML.parse(readFileSync(path,"utf8")) as any;
const workspace=toml(join(root,"Cargo.toml")).workspace,manifests=new Map<string,string>();
for(const member of workspace.members as string[]){const manifest=member+"/Cargo.toml",name=toml(join(root,manifest)).package?.name;if(name)manifests.set(name,manifest);}
const roots=process.argv.slice(2),queue=roots.length?[...roots]:[...new Set([...manifests.values(),...new Bun.Glob("🌎️hub/**/📦️packages/🦀️rust/Cargo.toml").scanSync({cwd:root})])],seen=new Set(queue);
for(const manifest of queue){
 const parsed=toml(join(root,manifest)),tables=[parsed,...Object.values(parsed.target??{})] as any[];
 for(const table of tables)for(const section of roots.length?["dependencies","build-dependencies"]:["dependencies","build-dependencies","dev-dependencies"])for(const [key,value] of Object.entries(table[section]??{}) as [string,any][]){
  const owner=join(dirname(manifest),parsed.package?.workspace??relative(dirname(manifest),"")),inherited=value?.workspace?toml(join(root,owner,"Cargo.toml")).workspace?.dependencies?.[key]?.path:undefined;
  const path=value?.path?join(dirname(manifest),value.path):inherited?join(owner,inherited):undefined;
  if(!path)continue;
  const next=relative(root,resolve(root,path,"Cargo.toml"));
  if(!seen.has(next)){seen.add(next);queue.push(next);}
 }
}
const over:string[]=[],near:string[]=[];
for(const manifest of queue){
 const crate=limitsReadCrateV1(root,manifest);if(!crate)continue;
 const closure=await limitsMeasureCrateV1(root,crate,{kinds:["lib","bin","build"],deferCompilerGenerated:false});if(!closure)continue;
 const axes=[["lines",closure.lines,crate.boundary.maxActiveLines],["bytes",closure.physical.bytes.value,crate.boundary.maxSourceBytes],["files",closure.physical.files.value,crate.boundary.maxSourceFiles]] as const;
 for(const [axis,value,limit] of axes)if(value>limit)over.push(`${crate.name} ${axis} ${value}/${limit}`);else if(value>limit*0.97)near.push(`${crate.name} ${axis} ${value}/${limit}`);
}
console.log(`measured ${queue.length} crates\nOVER\n${over.join("\n")}\nABOVE97\n${near.join("\n")}`);
