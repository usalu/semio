import {readFile} from "node:fs/promises";
import {resolve,dirname} from "node:path";
import {readRustSourceClosureV1} from "@semio-tech/process/artifacts/native-build/source";
const root=process.argv[2]??process.cwd(),manifest=resolve(root,"🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/📦️packages/🦀️rust/Cargo.toml"),parsed=Bun.TOML.parse(await Bun.file(manifest).text()) as {lib:{path:string}};
for(const cfg of [["target_arch=aarch64","target_os=macos","unix"],["target_arch=aarch64","target_os=macos","unix","test"]]){
 const observed=new Map<string,number>(),inputs=await readRustSourceClosureV1([resolve(dirname(manifest),parsed.lib.path)],root,cfg,async path=>{try{const bytes=await readFile(path);observed.set(path,bytes.byteLength);return bytes}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return null;throw error}},{manifestDirectory:dirname(manifest),generated:()=>undefined});
 console.log(JSON.stringify({cfg,reads:[...observed].map(([path,bytes])=>({path,bytes})),total:[...observed.values()].reduce((sum,n)=>sum+n,0),inputs:inputs.map(row=>({path:row.path,bytes:row.bytes,kind:row.kind}))}));
}
