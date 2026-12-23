/** 📏️ Counts the production source of every crate in a manifest list with the build's own reader (files, bytes, active lines) and lists those over or near their bounds, and those that cannot be read. Usage: bun crate-source-counts.ts <manifest list> [percent] */
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
const root=process.cwd(),share=Number(process.argv[3]??98);
const source=await import(resolve(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
const targets:Record<string,string[]>={
 wasm:['panic="abort"','target_arch="wasm32"','target_family="wasm"','target_os="wasi"','target_env="p2"','target_pointer_width="32"','target_endian="little"'],
 native:['panic="unwind"','unix','target_arch="aarch64"','target_family="unix"','target_os="macos"','target_vendor="apple"','target_pointer_width="64"','target_endian="little"'],
};
const read=async(path:string)=>{try{return new Uint8Array(readFileSync(path));}catch{return null;}};
let crates=0;const rows:{part:number;text:string}[]=[];
for(const line of readFileSync(process.argv[2]!,"utf8").split("\n").filter(Boolean)){
 const manifest=resolve(root,line),parsed=Bun.TOML.parse(readFileSync(manifest,"utf8")) as any,bound=parsed.package?.metadata?.semio?.["rust-source-boundary"];
 if(!parsed.package)continue;
 crates++;
 const entry=resolve(dirname(manifest),parsed.lib?.path??"src/lib.rs");
 for(const [target,cfg] of Object.entries(targets)){
  const features=(parsed.features?.default??[]).filter((row:string)=>!/[:/]/.test(row)).map((row:string)=>`feature="${row}"`);
  try{
   const counts=source.rustSourceCountsV1(await source.readRustSourceClosureV1([entry],root,[...cfg,...features],read,{manifestDirectory:dirname(manifest),generated:()=>undefined}));
   if(!bound)continue;
   const part=Math.max(counts.bytes/bound.maxSourceBytes,counts.files/bound.maxSourceFiles,counts.lines/bound.maxActiveLines)*100;
   if(part>=share)rows.push({part,text:`${part>100?"OVER":"near"} ${part.toFixed(1)}% ${parsed.package.name} ${target}: ${counts.bytes} bytes, ${counts.files} files, ${counts.lines} lines`});
  }catch(error){rows.push({part:999,text:`UNREADABLE ${parsed.package.name} ${target}: ${String((error as Error).message).replaceAll(root+"/","").slice(0,260)}`});}
 }
}
for(const row of rows.sort((left,right)=>right.part-left.part))console.log(row.text);
console.log(crates,"crates counted");
