import {readdir,readFile,writeFile} from "node:fs/promises";
import {join,dirname,resolve} from "node:path";
const root=process.cwd(),target=join(root,"✏️s/🔌️plugins/🧩️puzzle"),out=join(root,".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END/🗑️generated/puzzle-advisory.json"),api=await import(join(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
const cfg=["target_arch=\"wasm32\"","target_os=\"unknown\"","target_env=\"\"","target_family=\"wasm\"","target_pointer_width=\"32\"","target_endian=\"little\"","target_vendor=\"unknown\""],manifests:string[]=[];
async function walk(dir:string){for(const e of await readdir(dir,{withFileTypes:true})){if(e.isDirectory()&&!['target','node_modules','🤖️generated'].includes(e.name))await walk(join(dir,e.name));else if(e.isFile()&&e.name==='Cargo.toml')manifests.push(join(dir,e.name));}}
await walk(target);const rows=[];
for(const manifest of manifests.sort()){
 try{const toml=Bun.TOML.parse(await readFile(manifest,"utf8")) as any,name=toml.package?.name;if(typeof name!=="string"||!name.startsWith("semio-s-artifact-puzzle"))continue;const entry=resolve(dirname(manifest),toml.lib?.path??"src/lib.rs"),inputs=await api.readRustSourceClosureV1([entry],root,cfg,async(path:string)=>{try{return await readFile(path);}catch(e){if((e as NodeJS.ErrnoException).code==="ENOENT")return null;throw e;}},{manifestDirectory:dirname(manifest),generated:()=>undefined});rows.push({name,manifest:manifest.slice(root.length+1),files:inputs.length,bytes:inputs.reduce((n:number,x:any)=>n+x.bytes,0),lines:inputs.reduce((n:number,x:any)=>n+x.activeLines,0)});}catch(e){rows.push({manifest:manifest.slice(root.length+1),error:String(e)});}
}
await writeFile(out,JSON.stringify({cfg,rows},null,2));console.log(JSON.stringify({scanned:rows.length,over:rows.filter((x:any)=>x.bytes>262144||x.files>32||x.lines>4000),near:rows.filter((x:any)=>x.bytes>=220000&&x.bytes<=262144),errors:rows.filter((x:any)=>x.error)},null,2));
