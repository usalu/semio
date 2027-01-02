import {readRustSourceClosureV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import {isAbsolute,join,relative,resolve} from "node:path";
const arg=process.argv[2];
if(!arg||process.argv.length!==3||arg!=="--live"&&!isAbsolute(arg))throw Error("Provide --live or one absolute captured snapshot root");
const root=arg==="--live"?process.cwd():resolve(arg);
let source="live";
if(arg!=="--live"){
 const meta=await Bun.file(join(root,".snapshot.json")).json() as {version:number;origin:string;digest:string};
 if(meta.version!==1||resolve(meta.origin)!==resolve(process.cwd())||!/^[a-f0-9]{64}$/.test(meta.digest)||!root.endsWith("/"+meta.digest.slice(0,12)))throw Error("Exact managed checkout snapshot and workspace origin required");
 source=meta.digest;
}
const historic=await Bun.file(resolve(import.meta.dir,"native-closure-roots.json")).json() as {manifest:string;entry:string}[];
const known=[
 "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🦀️.rs",
 "🧰️framework/🔨️modules/🎒️pack/🔤️json/📥️decode/🧳️receiving/🫴️unique/🎟️source/🦀️.rs",
];
const inputs=[...historic,...known.map(entry=>({entry,manifest:entry.slice(0,entry.lastIndexOf("/"))}))];
const cfg=['target_arch="wasm32"','target_os="wasi"','target_env="p2"','target_family="wasm"'];
const read=async(path:string)=>{const f=Bun.file(path);return await f.exists()?new Uint8Array(await f.arrayBuffer()):null;};
let next=0,passed=0;
const generators=new Set<string>();
const errors:{entry:string;error:string}[]=[],unassessed:{entry:string;error:string}[]=[];
await Promise.all(Array.from({length:8},async()=>{while(next<inputs.length){const item=inputs[next++]!;const entry=resolve(root,item.entry),manifest=resolve(root,item.manifest);try{
 if(relative(root,entry).startsWith("..")||relative(root,manifest).startsWith(".."))throw Error("Out-of-snapshot root");
 if(!await Bun.file(entry).exists())throw Error("Historical entry missing from snapshot");
 await readRustSourceClosureV1([entry],root,cfg,read,{manifestDirectory:manifest,generated:file=>generators.add(relative(root,file))},undefined,false);passed++;
}catch(e){const row={entry:item.entry,error:String(e)};if(row.error.includes("source.generated-needs-compiler"))unassessed.push(row);else errors.push(row);}}}));
console.log(JSON.stringify({source,total:inputs.length,passed,errors,unassessed,generators:[...generators].sort(),limits:"Historical library roots plus two explicit modules; basic wasip2 cfg only, no Cargo feature graph or compiler proof of generated outputs."},null,2));
if(errors.length)process.exitCode=1;else if(unassessed.length)process.exitCode=2;
