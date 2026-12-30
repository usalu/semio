import {existsSync,lstatSync,readFileSync} from "node:fs";
import {dirname,relative,resolve} from "node:path";
const root=resolve("."),base=resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/");
const engine=await import(resolve(base,"🟨️.mjs"));
const rules=await import(resolve(base,"⚡️caching/🚀️bootstrap/🔌️nx-plugin/🧮️engine-digest/🟦️.ts"));
const runtime=await import(resolve(root,"🧰️framework/📦️packages/🟦️typescript/⚙️runtime/🏷️identity/🟦️.ts"));
const policy=rules.nxEnginePolicyV1(),local=(path:string)=>relative(root,path).replaceAll("\\","/");
const queue=["🟨️.mjs","📦️packages/🟦️typescript/📋️executors.json","⚡️caching/🚀️bootstrap/🔌️nx-plugin/🏃️execution/🟨️.mjs","⚡️caching/🚀️bootstrap/🔌️nx-plugin/📤️arguments/📜️script.ts","⚡️caching/🚀️bootstrap/🔌️nx-plugin/📤️arguments/🧬️schema/🔣️command.json","⚡️caching/🚀️bootstrap/🔌️nx-plugin/🧮️engine-digest/🟨️.mjs"].map(path=>resolve(base,path));
const seen=new Set<string>(),errors=[];
while(queue.length){
  const path=queue.pop()!;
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
      if(specifier.startsWith("."))queue.push(engine.nxBuildEngineSourceFileV1(path,specifier));
      else if(!specifier.includes(":")&&!runtime.isRuntimeBuiltinSpecifierV1(specifier)){
        const target=engine.nxBuildEngineWorkspacePackageFileV1(root,specifier);
        if(target)queue.push(target);
      }
    }catch(error){
      const fault=error as Error&{target?:string};
      if(fault.name==="PrivateEngineImportMissingError"&&(reference.optional===true||fault.target&&rules.nxEngineGeneratedOutputV1(local(fault.target),policy)))continue;
      errors.push({from:local(path),specifier,target:fault.target&&local(fault.target),message:fault.message});
    }
  }
}
for(const row of errors)console.log(JSON.stringify(row));
console.log(JSON.stringify({scanned:seen.size,problems:errors.length}));
if(errors.length)process.exitCode=1;
