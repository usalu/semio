import { readFile } from "node:fs/promises";
import { resolve, dirname } from "node:path";
import { readRustSourceClosureV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const root = resolve(process.env.HOME!, ".l/3f08/c/8b37a938c8da");
const hub=resolve(root, "🌎️hub"), cargo=resolve(hub, "🧩️compositions/🎥️shooting/📦️packages/🦀️rust/Cargo.toml");
const manifest=Bun.TOML.parse(await readFile(cargo, "utf8")) as any, workspace=Bun.TOML.parse(await readFile(resolve(hub, "Cargo.toml"), "utf8")) as any;
const entries: [string,string][] = [["semio-hub-shooting-component",resolve(hub,"🧩️compositions/🎥️shooting/🧩️component/🦀️.rs")],[manifest.package.name,resolve(dirname(cargo),manifest.lib.path)]];
for(const [name, spec] of Object.entries(manifest.dependencies) as [string,any][]) if(name.startsWith("semio-s-artifact-")) {const v=spec.workspace ? workspace.workspace.dependencies[name] : spec; const dir=resolve(spec.workspace?hub:dirname(cargo),v.path); const m=Bun.TOML.parse(await readFile(resolve(dir,"Cargo.toml"),"utf8")) as any; entries.push([name,resolve(dir,m.lib?.path??"src/lib.rs")]);}
const cfg=["target_family=\"wasm\"","target_arch=\"wasm32\"","target_os=\"wasi\"","target_env=\"p2\"","target_pointer_width=\"32\"","target_endian=\"little\"","feature=\"default\""];
const read=(path:string)=>readFile(path).catch((e:any)=>{if(e.code==="ENOENT")return null;throw e});
for(const [name,path] of entries)try{const files=await readRustSourceClosureV1([path],root,cfg,read,undefined,undefined,false);console.log(JSON.stringify({name,files:files.length}));}catch(e){console.log(JSON.stringify({name,error:String(e).split("\n")[0]}));}
