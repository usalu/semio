import { readdirSync,readFileSync,existsSync } from "node:fs";
import { resolve,dirname,join } from "node:path";
import { pathToFileURL } from "node:url";
const root=process.cwd();
const walker=await import(pathToFileURL(resolve(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts")).href);
const cfg=["target_arch=\"wasm32\"","target_os=\"wasi\"","target_env=\"p2\"","target_family=\"wasm\"","target_pointer_width=\"32\"","target_endian=\"little\""];
const manifests:string[]=[];function visit(p:string){for(const e of readdirSync(p,{withFileTypes:true})){const q=join(p,e.name);if(e.isDirectory())visit(q);else if(e.name==="Cargo.toml")manifests.push(q)}}visit(resolve(root,"✏️s/🔌️plugins/🀄️wfc"));
for(const manifest of manifests){const text=readFileSync(manifest,"utf8"),section=text.match(/\[lib\]([^\[]*)/),entry=section?.[1].match(/^path\s*=\s*\"([^\"]+)\"/m)?.[1]??"src/lib.rs",file=resolve(dirname(manifest),entry);if(!existsSync(file))continue;const inputs=await walker.readRustSourceClosureV1([file],root,cfg,async(p:string)=>{try{return readFileSync(p)}catch(e){if((e as NodeJS.ErrnoException).code==="ENOENT")return null;throw e}},{manifestDirectory:dirname(manifest),generated:()=>undefined});const counts=walker.rustSourceCountsV1(inputs);if(counts.files>32)console.log(JSON.stringify({manifest,counts}));}console.log(JSON.stringify({manifests:manifests.length,done:true}));
