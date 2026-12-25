import {readRustSourceClosureV1,rustSourceCountsV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import {limitsBoundaryV1,limitsCfgSetsV1,limitsDefaultFeaturesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts";
import {readFileSync,existsSync,readdirSync,statSync,writeFileSync} from "node:fs";
import {join,dirname,resolve,relative} from "node:path";

const [rootArg,out,overlay]=process.argv.slice(2),root=resolve(rootArg!),BIM="✏️s/🔌️plugins/🏙️bim",bim=join(root,BIM),over=overlay?resolve(overlay):undefined;
const physical=(p:string)=>{if(!over)return p;const inside=relative(bim,p);if(inside.startsWith(".."))return p;const q=join(over,inside);return existsSync(q)?q:p};
const manifests=new Set<string>();
const walk=(d:string,base:string)=>{for(const e of readdirSync(d,{withFileTypes:true})){const p=join(d,e.name);if(e.isDirectory()){if(e.name!=="target"&&e.name!=="node_modules")walk(p,base)}else if(e.name==="Cargo.toml")manifests.add(join(bim,relative(base,p)))}};
walk(bim,bim);if(over)walk(over,over);
const read=async(q:string)=>{const p=physical(q);return existsSync(p)&&statSync(p).isFile()?new Uint8Array(readFileSync(p)):null};
const rows:Record<string,any>={};
for(const manifest of [...manifests].sort()){
 let toml:any;try{toml=Bun.TOML.parse(readFileSync(physical(manifest),"utf8"))}catch{console.log("unparsable manifest",relative(root,manifest));continue}
 const name=toml.package?.name;if(!name)continue;
 const directory=dirname(manifest),limit=limitsBoundaryV1(toml.package?.metadata?.semio?.["rust-source-boundary"]??{});
 const lib=resolve(directory,toml.lib?.path??"src/lib.rs"),hasLib=existsSync(physical(lib));
 const standard=limitsDefaultFeaturesV1(toml.features??{}),all=Object.keys(toml.features??{}).filter(f=>f!=="default"&&f!=="component"&&f!=="component-app-assembly");
 const targets=(toml.test??[]).filter((t:any)=>t.path).map((t:any)=>resolve(directory,t.path));
 const measure=async(entries:string[],cfgs:string[][])=>{const worst={bytes:0,files:0,lines:0,errors:[] as string[]};
  for(const entry of entries)for(const cfg of cfgs){try{const c=rustSourceCountsV1(await readRustSourceClosureV1([entry],root,cfg,read,{manifestDirectory:directory,generated:()=>undefined,compilerGenerated:()=>{}}));for(const k of ["bytes","files","lines"] as const)worst[k]=Math.max(worst[k],c[k])}catch(e){worst.errors.push(String((e as Error).message).slice(0,200))}}
  return worst};
 const host=(features:readonly string[])=>[...limitsCfgSetsV1(features)[0]!.cfg];
 const testEntries=[...(hasLib&&toml.lib?.test!==false?[lib]:[]),...targets];
 rows[name]={manifest:relative(root,manifest),limit:{bytes:limit.maxSourceBytes,files:limit.maxSourceFiles,lines:limit.maxActiveLines},
  lib:await measure(hasLib?[lib]:[],limitsCfgSetsV1(standard).map(s=>[...s.cfg])),
  test:await measure(testEntries,[[...host(standard),"test"]]),
  testAll:await measure(testEntries,[[...host(all),"test"]])};
}
writeFileSync(out!,JSON.stringify(rows));
const isOver=(r:any)=>["lib","test","testAll"].some(k=>["bytes","files","lines"].some(a=>r[k][a]>r.limit[a]));
console.log(out,Object.keys(rows).length,"crates",Object.values(rows).filter(isOver).length,"over",Object.values(rows).reduce((n,r)=>n+r.lib.errors.length+r.test.errors.length+r.testAll.errors.length,0),"errors");
