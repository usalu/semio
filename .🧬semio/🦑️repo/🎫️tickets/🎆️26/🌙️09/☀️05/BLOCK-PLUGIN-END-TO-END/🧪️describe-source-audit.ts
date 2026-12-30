import {readFile} from "node:fs/promises";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";

const root=process.cwd();
const names=new Set<string>(JSON.parse(await readFile(new URL("./🗑️generated/describe-selected-names.json",import.meta.url),"utf8")));
const api=await import(pathToFileURL(resolve(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts")).href);
let checked=0; const found=new Set<string>();
for (const project of ["🧰️framework","✏️s","🌎️hub"]) {
 for await (const name of new Bun.Glob("**/Cargo.toml").scan({cwd:resolve(root,project),onlyFiles:true,followSymlinks:false})) {
  const manifest=resolve(root,project,name); let data:any;
  try {data=Bun.TOML.parse(await readFile(manifest,"utf8"));} catch {continue;}
  if(!names.has(data.package?.name)) continue;
  found.add(data.package.name); const dir=dirname(manifest);
  const entries=[...(data.lib?[data.lib.path??"src/lib.rs"]:[]),...(Array.isArray(data.bin)?data.bin.map((bin:any)=>bin.path).filter(Boolean):[])];
  for(const entry of entries){try {await api.readRustSourceClosureV1([resolve(dir,entry)],root,["target_arch=\"aarch64\"","target_os=\"macos\""],async(p:string)=>{try{return await readFile(p)}catch(e){if((e as NodeJS.ErrnoException).code==="ENOENT")return null;throw e;}},{manifestDirectory:dir,generated:()=>undefined});checked++;}catch(e){console.log(JSON.stringify({name:data.package.name,entry,error:String(e)}));}}
 }
}
console.log(JSON.stringify({checked,localNames:names.size,found:found.size,missing:[...names].filter(x=>!found.has(x))}));
