import {readRustSourceClosureV1,rustSourceCountsV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import {readFileSync,existsSync,readdirSync,statSync} from "node:fs";
import {join,dirname,resolve,relative} from "node:path";
import {execFileSync} from "node:child_process";
const [base,only,list,over]=process.argv.slice(2);
const root=resolve(base!),ov=over?resolve(over):undefined,BIM="✏️s/🔌️plugins/🏙️bim",ph=(p:string)=>ov&&relative(root,p).startsWith(BIM)?join(ov,relative(root,p)):p,lg=(p:string)=>p;
const walk=(d:string,out:string[])=>{for(const e of readdirSync(d,{withFileTypes:true})){const p=join(d,e.name);if(e.isDirectory()){if(e.name!=="target"&&e.name!=="node_modules")walk(p,out)}else if(e.name==="Cargo.toml")out.push(p)}return out};
const cfg0=execFileSync("rustc",["--print","cfg"]).toString().trim().split("\n").map(l=>l.replace(/="(.*)"$/,"=$1"));
for(const m of walk(ph(join(root,BIM)),[]).map(p=>ov?join(root,relative(ov,p)):p).sort()){
 const toml=Bun.TOML.parse(readFileSync(ph(m),"utf8")) as any,name=toml.package?.name;if(!name||(only&&!name.includes(only)&&only!=="*"))continue;
 const dir=dirname(m),entry=resolve(dir,toml.lib?.path??"src/lib.rs");if(!existsSync(ph(entry)))continue;
 const features=Object.keys(toml.features??{}).filter(f=>f!=="component"&&f!=="component-app-assembly").map(f=>"feature="+f);
 const row:string[]=[name];
 for(const [label,extra] of [["lib",[]],["testkit",features],["test",["test",...features]]] as const){
  try{const inputs=await readRustSourceClosureV1([entry],root,[...cfg0,...extra],async q=>{const p=ph(q);return existsSync(p)&&statSync(p).isFile()?new Uint8Array(readFileSync(p)):null},{manifestDirectory:dir,generated:()=>undefined,compilerGenerated:()=>{}});
   const c=rustSourceCountsV1(inputs);row.push(`${label} B=${c.bytes} F=${c.files} L=${c.lines} emb=${c.embedded.files}/${c.embedded.bytes}${c.bytes>262144||c.files>32||c.lines>4000?" OVER":""}`);
   if(list&&label==="test")for(const i of inputs)console.log("    ",i.kind,i.bytes,i.activeLines,i.path);
  }catch(e){row.push(label+" ERR "+String((e as Error).message).slice(0,200))}
 }
 console.log(row.join(" | "));
}
