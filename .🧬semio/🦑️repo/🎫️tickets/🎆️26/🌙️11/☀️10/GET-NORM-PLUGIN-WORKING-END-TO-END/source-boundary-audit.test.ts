import {test} from "bun:test";
import {join,resolve} from "node:path";
import {mkdirSync,writeFileSync} from "node:fs";
import {readFile} from "node:fs/promises";

/** 📏️ Measures every Rust crate of the workspace the way `admitOnceV1` counts it: every input the closure reads (authored source and `include_str!`/`include_bytes!` data alike) adds its bytes and one file, active lines count authored source only. The closure walk, cfg sets, entries and boundary are the repo's own (`readRustSourceClosureV1`, `limitsCfgSetsV1`, `limitsReadCrateV1`); run with `repo test-file`. */
const root=process.env.SEMIO_ROOT??"/Users/ueli/Documents/semio",ticket=join(root,".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END"),out=join(ticket,"🗑️generated/boundary-audit");
type Peak={files:number;bytes:number;lines:number;authoredBytes:number;authoredFiles:number;at:string};
const zero=():Peak=>({files:0,bytes:0,lines:0,authoredBytes:0,authoredFiles:0,at:""});
test("audit every crate against the source boundary",async()=>{
 const crates=await import(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts"));
 const closure=await import(join(root,"🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
 const read=async(path:string)=>{try{return new Uint8Array(await readFile(path));}catch{return null;}};
 const listed=Bun.spawnSync(["git","ls-files","-z","-co","--exclude-standard","--","*Cargo.toml"],{cwd:root}).stdout.toString().split("\0").filter(path=>path.endsWith("Cargo.toml")&&!path.includes("node_modules")&&!path.includes("🎫️tickets"));
 const rows:any[]=[];let skipped=0;
 for(const manifest of [...new Set(listed)].sort()){
  const crate=crates.limitsReadCrateV1(root,manifest);
  if(crate===undefined){skipped++;continue;}
  const sets=crates.limitsCfgSetsV1(crate.features),manifestDirectory=resolve(root,manifest,"..");
  const prod=zero(),all=zero();let measured=false;
  for(const entry of crate.entries){
   const production=["lib","bin","build"].includes(entry.kind);
   for(const set of production?sets:sets.slice(0,1).map((s:any)=>({name:s.name,cfg:[...s.cfg,"test"]}))){
    let inputs:any[];try{inputs=await closure.readRustSourceClosureV1([entry.path],root,set.cfg,read,{manifestDirectory,generated:()=>undefined});}catch{continue;}
    measured=true;
    const authored=inputs.filter(i=>i.kind!=="embedded"),peak={files:inputs.length,bytes:inputs.reduce((s,i)=>s+i.bytes,0),lines:inputs.reduce((s,i)=>s+i.activeLines,0),authoredBytes:authored.reduce((s,i)=>s+i.bytes,0),authoredFiles:authored.length,at:entry.kind+" "+set.name+" "+entry.path.slice(root.length+1)};
    for(const target of production?[prod,all]:[all]){
     const ratio=(p:Peak)=>Math.max(p.files/crate.boundary.maxSourceFiles,p.bytes/crate.boundary.maxSourceBytes,p.lines/crate.boundary.maxActiveLines);
     for(const axis of ["files","bytes","lines","authoredBytes","authoredFiles"] as const)target[axis]=Math.max(target[axis],peak[axis]);
     if(ratio(peak)>=ratio({...target,files:0,bytes:0,lines:0}))target.at=target.at&&ratio(peak)<ratio(target)?target.at:peak.at;
    }
   }
  }
  if(!measured){skipped++;continue;}
  const b=crate.boundary,pct=(p:Peak)=>Math.max(p.files/b.maxSourceFiles,p.bytes/b.maxSourceBytes,p.lines/b.maxActiveLines);
  rows.push({name:crate.name,manifest,maxFiles:b.maxSourceFiles,maxBytes:b.maxSourceBytes,maxLines:b.maxActiveLines,prod,all,prodPct:pct(prod),allPct:pct(all),deps:[]});
 }
 mkdirSync(out,{recursive:true});
 rows.sort((a,b)=>b.prodPct-a.prodPct||b.allPct-a.allPct);
 writeFileSync(join(out,"results.json"),JSON.stringify(rows,null,1));
 console.log("crates",rows.length,"skipped",skipped);
 const line=(row:any)=>`${(row.prodPct*100).toFixed(1)}% (all ${(row.allPct*100).toFixed(1)}%) ${row.name} files ${row.prod.files}/${row.maxFiles} bytes ${row.prod.bytes}/${row.maxBytes} (authored ${row.prod.authoredBytes}) lines ${row.prod.lines}/${row.maxLines} | ${row.manifest}`;
 for(const row of rows.filter(row=>Math.max(row.prodPct,row.allPct)>=0.9))console.log(line(row));
},900000);
