/** 🧬️ Locates the actual physical observer and registered adapter sources for the offline Linux fixture. */
import {readFileSync,statSync} from "node:fs";
import {dirname,relative,resolve} from "node:path";
const root=process.cwd();
const build=resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const registry=JSON.parse(readFileSync(resolve(build,"🔌️backends/📋️registry/🔣️.json"),"utf8"));
const files=new Set<string>(),unresolved=new Set<string>(),walk=[resolve(build,"🌐️remote-cache/📊️status/🟦️.ts"),
 resolve(build,"🔌️backends/🚚️loading/🟦️.ts"),resolve(build,"🔌️backends/📜️registry/🟦️.ts"),
 resolve(build,"🌐️remote-cache/🖥️server/🟦️.ts"),resolve(build,"🌐️remote-cache/🛰️fleet/📣️publication/🟦️.ts"),
 ...registry.backends.map((row:{module:string})=>resolve(build,"🔌️backends",row.module))];
for(const file of walk){
 if(files.has(file))continue;
 const path=relative(root,file);
 if(path.startsWith("..")||!statSync(file).isFile())throw Error("One relative fixture source required: "+path);
 files.add(file);
 if(!/\.(?:[cm]?[jt]sx?)$/u.test(file))continue;
 const loader=/\.tsx$/u.test(file)?"tsx":/\.[cm]?ts$/u.test(file)?"ts":/\.jsx$/u.test(file)?"jsx":"js";
 const source=readFileSync(file,"utf8").replace(/^#![^\r\n]*(?:\r?\n|$)/u,"");
 const imports=new Bun.Transpiler({loader}).scanImports(source).map(item=>item.path);
 for(const match of source.matchAll(/\bcreateRequire\(import\.meta\.url\)\((["'])([^"']+)\1\)/gu))if(match[2]!=="../🟢️node/🟦️.ts")imports.push(match[2]!);
 for(const match of source.matchAll(/async remoteCache\(\)\{[^\n]*?\bimport\((["'])(\.{1,2}\/[^"']+)\1\)/gu))imports.push(match[2]!);
 for(const match of source.matchAll(/\bnew URL\((["'])(\.{1,2}\/[^"']+)\1,\s*physicalSourceOriginV1\(/gu))imports.push(match[2]!);
 for(const specifier of imports){
  if(specifier==="@iarna/toml"&&path.includes("/🧪️tests/"))continue;
  if(!specifier.startsWith(".")){if(!specifier.startsWith("node:")&&!specifier.startsWith("bun:"))unresolved.add(path+" → "+specifier);continue;}
  try{const target=Bun.resolveSync(specifier,dirname(file));walk.push(target);}
  catch{unresolved.add(path+" → "+specifier);}
 }

}
console.log(JSON.stringify({files:[...files].map(path=>relative(root,path)).sort(),unresolved:[...unresolved].sort()}));
