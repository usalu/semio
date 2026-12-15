import {readFileSync,readdirSync,statSync,writeFileSync} from "node:fs";
import {join,relative,sep} from "node:path";
const root=process.env.ROOT!,lock=process.env.LOCK!,mods=process.env.MODS!,policyPath=process.env.POLICY!,out=process.env.OUT!,logNames=process.env.LOGNAMES?.split("\n").filter(Boolean)??[];
const {limitsReadCrateV1,limitsCfgSetsV1}=await import(mods+"/🚧️limits/🦀️crates/🟦️.ts");
const src=await import(process.env.SRC!+"/🟦️.ts");
const adm=await import(process.env.SRC!+"/🎟️admission/🟦️.ts");
const policy=JSON.parse(readFileSync(policyPath,"utf8")).storage.sourceBoundary;
const text=readFileSync(lock,"utf8"),paths=new Set<string>();
for(const block of text.split("[[package]]").slice(1))if(!/^source = /m.test(block)){const n=/^name = "([^"]+)"/m.exec(block);if(n)paths.add(n[1]!);}
if(process.env.NAMES){paths.clear();for(const n of process.env.NAMES.split(","))paths.add(n);}
const byName=new Map<string,string[]>();
const walk=(dir:string)=>{for(const e of readdirSync(dir,{withFileTypes:true})){if(e.name.startsWith(".")||e.name==="target"||e.name==="node_modules")continue;const p=join(dir,e.name);if(e.isDirectory())walk(p);else if(e.name==="Cargo.toml"){const t=readFileSync(p,"utf8"),m=/^\[package\][\s\S]*?^name\s*=\s*"([^"]+)"/m.exec(t);if(m){const a=byName.get(m[1]!)??[];a.push(relative(root,p).split(sep).join("/"));byName.set(m[1]!,a);}}}};
walk(root);
const kindOf:Record<string,string>={lib:"library","lib-test":"test",test:"test",build:"custom-build",bin:"binary",example:"example",bench:"bench"};
const read=async(p:string)=>{try{return new Uint8Array(readFileSync(p));}catch{return null;}};
const rows:any[]=[],missing:string[]=[];
for(const name of [...paths].sort()){
 const ms=byName.get(name);if(!ms){missing.push(name);continue;}
 for(const manifest of ms){
  const crate=limitsReadCrateV1(root,manifest);if(!crate){missing.push(name+"(unparsed)");continue;}
  for(const entry of crate.entries){
   const unitLimit=(policy.unitLimits??[]).find((r:any)=>r.manifest===manifest&&r.packageName===name&&r.kind===kindOf[entry.kind]);
   const base=unitLimit??policy;
   const meta0=(Bun as any).TOML.parse(readFileSync(join(root,manifest),'utf8')),meta=(Bun as any).TOML.parse(readFileSync(join(root,manifest),'utf8'))?.package?.metadata?.semio?.['rust-source-boundary'],own={maxSourceBytes:meta?.maxSourceBytes??Infinity,maxSourceFiles:meta?.maxSourceFiles??Infinity,maxActiveLines:meta?.maxActiveLines??Infinity};
   const lim={maxSourceBytes:Math.min(base.maxSourceBytes,own.maxSourceBytes),maxSourceFiles:Math.min(base.maxSourceFiles,own.maxSourceFiles),maxActiveLines:Math.min(base.maxActiveLines,own.maxActiveLines)};
   const allf=process.env.ALLFEAT?[...new Set([...Object.keys(meta0?.features??{}),...Object.entries({...(meta0?.dependencies??{})}).filter(([,v]:any)=>v?.optional).map(([k])=>k)])].filter(k=>k!=='default').sort():crate.features;
   for(const set of limitsCfgSetsV1(allf)){
    const cfg=entry.kind==="lib-test"||entry.kind==="test"||entry.kind==="bench"?[...set.cfg,"test"]:set.cfg;
    try{
     const inputs=await src.readRustSourceClosureV1([entry.path],entry.path.startsWith(root)?root:root,cfg,async(p:string)=>read(p),{manifestDirectory:join(root,manifest,".."),generated:()=>undefined,compilerGenerated:()=>undefined},undefined,false);
     const c=src.rustSourceCountsV1(inputs);
     rows.push({name,manifest,kind:entry.kind,set:set.name,files:c.files,bytes:c.bytes,lines:c.lines,lim,unitLimited:!!unitLimit,excess:adm.cargoSourceBoundaryExcessV1({version:1,...lim},c)});
    }catch(e:any){rows.push({name,manifest,kind:entry.kind,set:set.name,error:String(e?.message??e).slice(0,200)});}
   }
  }
 }
}
writeFileSync(out,JSON.stringify({rows,missing,pathPackages:paths.size},null,1));
console.log(rows.length,"rows",missing.length,"missing",paths.size,"path pkgs");
