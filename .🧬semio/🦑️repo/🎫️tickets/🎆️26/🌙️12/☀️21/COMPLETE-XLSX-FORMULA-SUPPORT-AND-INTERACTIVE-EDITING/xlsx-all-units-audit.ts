import { readFile, readdir } from "node:fs/promises";
import { resolve,dirname,join,relative } from "node:path";
import { readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const root=resolve("."), base=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx");
const policy=JSON.parse(await readFile("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json","utf8")).storage.sourceBoundary;
const read=async(path:string)=>{try{return new Uint8Array(await readFile(path));}catch(e){if((e as NodeJS.ErrnoException).code==="ENOENT")return null;throw e;}};
async function* manifests(dir:string):AsyncGenerator<string>{for(const row of await readdir(dir,{withFileTypes:true})){const p=join(dir,row.name);if(row.isDirectory() && row.name!=="🧪️tests")yield* manifests(p);else if(row.isFile()&&row.name==="Cargo.toml")yield p;}}
const failures=[]; let audited=0;
for await(const path of manifests(base)){const manifest=await readFile(path,"utf8"), name=/^name\s*=\s*"([^"]+)"/m.exec(manifest)?.[1], lib=/^\[lib\]\s*\n([\s\S]*?)(?=^\[|\z)/m.exec(manifest), entry=lib&&/^path\s*=\s*"([^"]+)"/m.exec(lib[1])?.[1];if(!name||!entry)continue;
 const owner={manifestDirectory:dirname(path),generated:()=>{},compilerGenerated:()=>{}};
 try { const rows=await readRustSourceClosureV1([resolve(dirname(path),entry)],root,["target_arch=\"wasm32\"","target_os=\"unknown\"","target_family=\"wasm\""],read,owner); const counts=rustSourceCountsV1(rows), relativeManifest=relative(root,path);const limit=policy.unitLimits.find((r:any)=>r.manifest===relativeManifest&&r.packageName===name&&r.kind==="library")??policy;audited++;if(counts.files>limit.maxSourceFiles||counts.bytes>limit.maxSourceBytes||counts.lines>limit.maxActiveLines)failures.push({name,counts,limit:{bytes:limit.maxSourceBytes,lines:limit.maxActiveLines,files:limit.maxSourceFiles}}); } catch(e) {failures.push({name,error:String(e)});} }
console.log(JSON.stringify({audited,failures},null,2)); if(failures.length)process.exitCode=1;
