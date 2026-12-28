/** 🕳️ Follows every path crate reachable from a workspace and names missing manifests, workspace entries, module files and lock entries, and path entries whose crate has another name. Usage: bun workspace-gaps.ts <workspace folder>... */
import {existsSync,readFileSync} from "node:fs";
import {dirname,join,normalize} from "node:path";
type Table=Record<string,any>;
const cache=new Map<string,Table>(),read=(file:string):Table=>{let table=cache.get(file);if(!table)cache.set(file,table=Bun.TOML.parse(readFileSync(file,"utf8")) as Table);return table;};
const rootOf=(file:string,table:Table):string=>{
  if(table.workspace)return file;
  if(typeof table.package?.workspace==="string")return normalize(join(dirname(file),table.package.workspace,"Cargo.toml"));
  for(let folder=dirname(dirname(file));folder!=="."&&folder!=="/";folder=dirname(folder)){const up=join(folder,"Cargo.toml");if(existsSync(up)&&read(up).workspace)return up;}
  return "Cargo.toml";
};
const token=/\/\/[^\n]*|\/\*[\s\S]*?\*\/|r(#*)"[\s\S]*?"\1|b?"(?:\\[\s\S]|[^"\\])*"|b?'(?:\\[^\n]{1,10}|[^'\\\n])'|#!?\[\s*path\s*=\s*"([^"]+)"\s*\]|#\[\s*(cfg)\b|\bmod\s+(?:r#)?(\w+)\s*([;{])|[{};]/gu;
const modules=(file:string,gaps:Set<string>,seen:Set<string>):void=>{
  if(seen.has(file))return;seen.add(file);
  const folders=[{base:dirname(file),gated:false,depth:0}];let depth=0,path:string|undefined,gated=false;
  for(const [text,,named,cfg,name,end] of readFileSync(file,"utf8").matchAll(token)){
    if(named!==undefined){path=named;continue;}
    if(cfg){gated=true;continue;}
    const top=folders.at(-1)!;
    if(end==="{"){depth++;folders.push({base:join(top.base,path??name!),gated:gated||top.gated,depth});}
    else if(end===";"){
      if(path!==undefined){const target=normalize(join(top.base,path)),closed=gated||top.gated;if(existsSync(target)){if(!closed)modules(target,gaps,seen);}else gaps.add(`${closed?"gated module":"MODULE"} ${target} <- ${file}`);}
    }
    else if(text==="{")depth++;
    else if(text==="}"){if(folders.length>1&&top.depth===depth)folders.pop();depth--;}
    else if(text!==";")continue;
    path=undefined;gated=false;
  }
};
for(const folder of process.argv.slice(2)){
  const top=normalize(join(folder,"Cargo.toml")),root=read(top),gaps=new Set<string>(),crates=new Map<string,Set<string>>(),optional=new Map<string,Set<string>>(),seen=new Set<string>(),queue=root.workspace.members.map((member:string)=>normalize(join(folder,member,"Cargo.toml"))),members=new Set<string>(queue);
  while(queue.length){
    const file=queue.pop()!;if(seen.has(file))continue;seen.add(file);
    if(!existsSync(file)){gaps.add(`MANIFEST ${file}`);continue;}
    const table=read(file),own=rootOf(file,table),shared=existsSync(own)?read(own).workspace?.dependencies??{}:{},names=new Set<string>(),maybe=new Set<string>(),member=members.has(file)||file.startsWith(folder);
    for(const section of [table,...Object.values(table.target??{}) as Table[]])for(const kind of ["dependencies","build-dependencies",...member?["dev-dependencies"]:[]])for(const [key,value] of Object.entries(section[kind]??{}) as [string,any][]){
      let spec=value,base=dirname(file);
      if(value?.workspace===true){spec=shared[key];base=dirname(own);if(spec===undefined){gaps.add(`ENTRY ${key} in ${own} <- ${file}`);continue;}}
      if(!(value?.optional&&!member))names.add(spec?.package??key);else maybe.add(spec?.package??key);
      if(spec?.path){const target=normalize(join(base,spec.path,"Cargo.toml"));queue.push(target);if(existsSync(target)&&read(target).package.name!==(spec.package??key))gaps.add(`NAME ${key} asks for ${spec.package??key}, ${target} is ${read(target).package.name} <- ${value?.workspace===true?own:file}`);}
    }
    crates.set(table.package.name,names);optional.set(table.package.name,maybe);
    const library=table.lib?.path&&normalize(join(dirname(file),table.lib.path));
    if(library){if(existsSync(library))modules(library,gaps,new Set());else gaps.add(`LIBRARY ${library} <- ${file}`);}
  }
  const lock=new Map<string,Set<string>>();
  for(const block of readFileSync(join(folder,"Cargo.lock"),"utf8").split("[[package]]\n").slice(1))if(!block.includes("\nsource = "))lock.set(/^name = "(.+?)"/mu.exec(block)![1]!,new Set([...block.matchAll(/^ "([^" ]+)/gmu)].map(match=>match[1]!)));
  for(const [name,names] of crates){const listed=lock.get(name);if(!listed){gaps.add(`LOCK lacks ${name}`);continue;}for(const one of names)if(!listed.has(one))gaps.add(`LOCK ${name} lacks ${one}`);for(const one of listed)if(!names.has(one)&&!optional.get(name)!.has(one))gaps.add(`LOCK ${name} has extra ${one}`);}
  console.log(`== ${folder}: ${crates.size} crates, ${gaps.size} gaps`);for(const gap of [...gaps].sort())console.log(gap);
}
