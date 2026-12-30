import {existsSync,lstatSync,readFileSync} from "node:fs";
import {dirname,relative,resolve} from "node:path";
const root=resolve("."),base=resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/");
const engine=await import(resolve(base,"🟨️.mjs"));
const rules=await import(resolve(base,"⚡️caching/🚀️bootstrap/🔌️nx-plugin/🧮️engine-digest/🟦️.ts"));
const runtime=await import(resolve(root,"🧰️framework/📦️packages/🟦️typescript/⚙️runtime/🏷️identity/🟦️.ts"));
const policy=rules.nxEnginePolicyV1(),local=(path:string)=>relative(root,path).replaceAll("\\","/");
const start=resolve(base,"⚡️caching/🦀️cargo/📜️script.ts"),queue=[start],parents=new Map<string,{owner:string;specifier:string}>();
const follow=(owner:string,specifier:string,target:string)=>{if(target!==start&&!parents.has(target)){parents.set(target,{owner,specifier});queue.push(target);}};
const seen=new Set<string>(),errors=[];
for(let index=0;index<queue.length;index++){
  const path=queue[index]!;
  if(seen.has(path))continue;
  seen.add(path);
  if(path.endsWith(".json"))continue;
  for(const reference of engine.nxBuildEngineReferencesV1(readFileSync(path,"utf8"))){
    const {specifier}=reference;
    if(reference.kind==="file-url"){
      const absolute=resolve(dirname(path),specifier);
      if(existsSync(absolute)&&lstatSync(absolute).isDirectory()||rules.nxEngineSpawnOnlyV1(local(path),specifier,policy))continue;
    }else if(reference.kind!=="module")continue;
    try{
      if(specifier.startsWith("."))follow(path,specifier,engine.nxBuildEngineSourceFileV1(path,specifier));
      else if(!specifier.includes(":")&&!runtime.isRuntimeBuiltinSpecifierV1(specifier)){
        const target=engine.nxBuildEngineWorkspacePackageFileV1(root,specifier);
        if(target)follow(path,specifier,target);
      }
    }catch(error){
      const fault=error as Error&{target?:string};
      if(fault.name==="PrivateEngineImportMissingError"&&(reference.optional===true||fault.target&&rules.nxEngineGeneratedOutputV1(local(fault.target),policy)))continue;
      errors.push({from:local(path),specifier,target:fault.target&&local(fault.target),message:fault.message});
    }
  }
}
for(const target of seen){if(!target.includes("/🖼️assets/")&&!target.includes("/🤖️generated/"))continue;const chain=[];for(let path=target;parents.has(path);){const edge=parents.get(path)!;chain.push({from:local(edge.owner),import:edge.specifier,to:local(path)});path=edge.owner;}console.log(JSON.stringify({target:local(target),via:chain.slice(0,2)}));}
console.log(JSON.stringify({scanned:seen.size,missing:errors.length}));
