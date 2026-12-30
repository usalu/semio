import { readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { pathToFileURL } from "node:url";
const root = process.cwd();
const reader = "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const { readRustSourceClosureV1, rustSourceCountsV1 } = await import(pathToFileURL(resolve(root, reader)).href);
const manifests = new Map<string, any>();
for await (const path of new Bun.Glob("**/Cargo.toml").scan({cwd:root, onlyFiles:true, followSymlinks:false})) {
  if (path.includes("node_modules/") || path.includes("target/") || path.startsWith(".cache/") || path.includes("🗑️generated/")) continue;
  try { const data = Bun.TOML.parse(await readFile(resolve(root,path),"utf8")); if (data.package?.name) manifests.set(data.package.name,{path:resolve(root,path),data}); } catch {}
}
const seeds = [...manifests.keys()].filter(x => /^(semio-)?(plugin-)?(block|puzzle)(-|$)/.test(x));
const seen = new Set<string>(), queue = [...seeds];
while(queue.length) { const name=queue.shift()!; if(seen.has(name)) continue; seen.add(name); const item=manifests.get(name); if(!item) continue; for(const group of [item.data.dependencies,item.data["build-dependencies"],...Object.values(item.data.target ?? {}).map((v:any)=>v.dependencies)]) for(const [key,value] of Object.entries(group ?? {})) {const dep=value as any; const actual=dep?.package ?? key; if(manifests.has(actual)) queue.push(actual); } }
console.log(JSON.stringify({seeds,graphCount:seen.size, caveat:"Advisory graph overapproximates target/optional dependencies and omits workspace aliases and feature-specific cfg. All findings require the release receipt for confirmation."}));
for(const name of seen) {const item=manifests.get(name); const limit=item?.data.package?.metadata?.semio?.["rust-source-boundary"]; if(!limit) continue; const dir=dirname(item.path); const lib=item.data.lib?.path ?? "src/lib.rs"; try { const closure=await readRustSourceClosureV1([resolve(dir,lib)],root,["target_arch=\"wasm32\"","target_os=\"wasi\""],async (p:string)=>{try{return await readFile(p)}catch(e){if((e as NodeJS.ErrnoException).code==="ENOENT")return null;throw e;}},{manifestDirectory:dir,generated:()=>undefined}); const observed=rustSourceCountsV1(closure); const ratio=Math.max(observed.bytes/limit.maxSourceBytes,observed.files/limit.maxSourceFiles,observed.lines/limit.maxActiveLines); if(ratio>=0.9) console.log(JSON.stringify({name,manifest:item.path,observed,limit,ratio})); } catch(error) {console.log(JSON.stringify({name,manifest:item.path,uncertain:String(error)}));} }
