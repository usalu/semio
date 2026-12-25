/** 📏️ Measures Rust crates against their source boundary with the admission rule's own closure reader and counter.
 * usage: bun measure.ts [--stage=<tree>] [--min=<ratio>] [--files] [--only=<name,...>] [--shard=<index>/<count>] [--gis]
 * --gis: only the crates and features the GIS browser playgrounds reach. */
import {existsSync,readFileSync,readdirSync} from "node:fs";
import {readFile} from "node:fs/promises";
import {gisClosure} from "./closure.ts";
import {execFileSync} from "node:child_process";
import {dirname,join,relative,resolve} from "node:path";
const root=resolve(import.meta.dirname,"../../../../../../.."),native=join(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source");
const {readRustSourceClosureV1,rustSourceCountsV1,createRustSourceAnalysisV1}=await import(join(native,"🟦️.ts"));
const {mergeCargoCfgFeaturesV1,effectiveCargoSourceBoundaryV1,cargoSourceBoundaryExcessV1}=await import(join(native,"🎟️admission/🟦️.ts"));
const option=(name:string)=>process.argv.find(arg=>arg.startsWith("--"+name+"="))?.slice(name.length+3);
const stage=option("stage")&&resolve(option("stage")!),min=Number(option("min")??0.9),only=option("only")?.split(",");
const live=(path:string)=>{const staged=stage&&join(stage,relative(root,path));return staged&&existsSync(staged)?staged:path;};
const cfgOf=(target?:string)=>execFileSync("rustc",["--print","cfg",...(target?["--target",target]:[])],{encoding:"utf8"}).trim().split("\n");
const targets={wasm32:cfgOf("wasm32-unknown-unknown"),host:cfgOf()};
const manifests=new Set<string>();
const walk=(base:string,at:string)=>{for(const row of readdirSync(join(base,at),{withFileTypes:true})){if(row.isDirectory()){if(!["node_modules","target",".git",".cache","🎫️tickets"].includes(row.name))walk(base,join(at,row.name));}else if(row.name==="Cargo.toml")manifests.add(join(root,at,row.name));}};
for(const top of ["🧰️framework","✏️s","🌎️hub"]){walk(root,top);if(stage&&existsSync(join(stage,top)))walk(stage,top);}
const [shard,shards]=(option("shard")??"0/1").split("/").map(Number),gis=process.argv.includes("--gis")?gisClosure(root,live,targets):undefined;
const selectedManifests=[...manifests].sort().filter((path,index)=>(index%(shards??1))===shard&&(!gis||gis.has(path)));
const analysis=createRustSourceAnalysisV1(),rows:any[]=[];
for(const path of selectedManifests){
 const manifest=Bun.TOML.parse(readFileSync(live(path),"utf8")) as any,boundary=manifest.package?.metadata?.semio?.["rust-source-boundary"];
 if(!manifest.package||!manifest.lib?.path&&!boundary||only&&!only.includes(manifest.package.name))continue;
 const entry=resolve(dirname(path),manifest.lib?.path??"src/lib.rs"),features=Object.keys(manifest.features??{});
 const limits=effectiveCargoSourceBoundaryV1({version:1,maxSourceBytes:262144,maxSourceFiles:128,maxActiveLines:16384},boundary??null);
 for(const [target,cfg] of Object.entries(targets))for(const [mode,selected] of (gis?(gis.get(path)![target]?[["gis",gis.get(path)![target]!]]:[]):[["none",[]],...(features.length?[["all",features]]:[])]) as [string,string[]][]){
  try{
   const inputs=await readRustSourceClosureV1([entry],root,mergeCargoCfgFeaturesV1([...cfg,"debug_assertions"],selected),async(file:string)=>readFile(live(file)).catch(()=>null),{manifestDirectory:dirname(path),generated:()=>undefined},analysis);
   const counts=rustSourceCountsV1(inputs);
   rows.push({name:manifest.package.name,target,mode,...counts,limits,excess:cargoSourceBoundaryExcessV1(limits,counts),path,inputs});
  }catch(error){rows.push({name:manifest.package.name,target,mode,error:String((error as Error).message).slice(0,300),path});}
 }
}
const ratio=(row:any)=>row.error?0:Math.max(row.bytes/row.limits.maxSourceBytes,row.files/row.limits.maxSourceFiles,row.lines/row.limits.maxActiveLines);
rows.sort((a,b)=>ratio(b)-ratio(a));
for(const row of rows){
 if(row.error){if(only||process.argv.includes("--errors"))console.log("ERROR",row.name,row.target,row.mode,row.error);continue;}
 if(!only&&ratio(row)<min)continue;
 console.log(`${row.excess.length?"OVER":"ok"} ${row.name} ${row.target}/${row.mode} bytes=${row.bytes}/${row.limits.maxSourceBytes} files=${row.files}/${row.limits.maxSourceFiles} lines=${row.lines}/${row.limits.maxActiveLines}`);
 if(process.argv.includes("--files"))for(const input of [...row.inputs].sort((a:any,b:any)=>b.bytes-a.bytes))console.log("  ",input.kind,input.bytes,input.activeLines,relative(root,resolve(root,input.path)));
}
console.log("crates",new Set(rows.map(row=>row.path)).size,"errors",rows.filter(row=>row.error).length);
