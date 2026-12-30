import { readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { pathToFileURL } from "node:url";
const root=process.cwd();
const api=await import(pathToFileURL(resolve(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts")).href);
for (const project of ["✏️s/🔌️plugins/🧱️block","✏️s/🔌️plugins/🧩️puzzle"]) {
 for await (const name of new Bun.Glob("**/Cargo.toml").scan({cwd:resolve(root,project),onlyFiles:true,followSymlinks:false})) {
  const manifest=resolve(root,project,name); let data:any;try {data=Bun.TOML.parse(await readFile(manifest,"utf8"));} catch {continue;}
  const limits=data.package?.metadata?.semio?.["rust-source-boundary"] ?? {maxSourceFiles:32,maxSourceBytes:262144,maxActiveLines:4000}; if(!data.package?.name) continue;
  const dir=dirname(manifest), entry=resolve(dir,data.lib?.path??"src/lib.rs");
  try {const rows=await api.readRustSourceClosureV1([entry],root,["target_arch=\"wasm32\"","target_os=\"wasi\""],async(p:string)=>{try{return await readFile(p)}catch(e){if((e as NodeJS.ErrnoException).code==="ENOENT")return null;throw e;}},{manifestDirectory:dir,generated:()=>undefined});const counts=api.rustSourceCountsV1(rows);const ratio=Math.max(counts.files/limits.maxSourceFiles,counts.bytes/limits.maxSourceBytes,counts.lines/limits.maxActiveLines);if(ratio>=0.9)console.log(JSON.stringify({name:data.package.name,manifest,counts,limits,ratio}));} catch(e){console.log(JSON.stringify({name:data.package.name,uncertain:String(e)}));}
 }
}
