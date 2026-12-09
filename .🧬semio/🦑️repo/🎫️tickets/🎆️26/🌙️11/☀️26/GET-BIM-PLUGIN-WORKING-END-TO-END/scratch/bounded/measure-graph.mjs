import{heapStats}from"bun:jsc";
import{readFileSync,mkdtempSync,rmSync}from"node:fs";
import{brotliDecompressSync}from"node:zlib";
import{tmpdir}from"node:os";
import{join}from"node:path";
const live=()=>{for(let at=0;at<3;at++)Bun.gc(true);const s=heapStats();return(s.heapSize+s.extraMemorySize)/1048576;};
const mode=process.argv[2],directory="/Users/ueli/Documents/semio/.cache/f/closure-graph";
const build="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/";
const base=live();
if(mode==="objects"){
 const module=await import(build+"🕸️graph/📥️inference/🧭️script-inputs/🌳️closure-graph/🟨️.mjs");
 const afterImport=live();
 const graph=module.loadClosureGraphSyncV1(directory);
 const loaded=live();
 console.log(JSON.stringify({mode,importMegabytes:+(afterImport-base).toFixed(1),graphMegabytes:+(loaded-afterImport).toFixed(1),nodes:graph.stats().nodes}));
}else{
 const{createPagedStringTableV1}=await import("./paged-strings.mjs"),{columnarWitnessV1}=await import("./columnar-witness.mjs");
 const work=mkdtempSync(join(tmpdir(),"measure-graph-")),table=createPagedStringTableV1({file:join(work,"s.bin")});
 const head=JSON.parse(readFileSync(join(directory,"head.json"),"utf8")),read=name=>JSON.parse(brotliDecompressSync(readFileSync(join(directory,"c",name+".json.br"))).toString("utf8"));
 let pool=head.pool?read(head.pool).bases:[];const bases=pool.map(base=>columnarWitnessV1(base,table));pool=undefined;
 const records=new Map();let checked=0,columnBytes=0,witnessCount=0,bytes=0,samples=[];
 for(const digest of head.chunks)if(digest!==null)for(const[key,name,kind,rowDigest,edges,extra]of read(digest).records){
  let kept=extra;
  if(extra?.witness&&typeof extra.witness==="object"){const witness={...extra.witness};if(typeof witness.base==="number")witness.base=bases[witness.base];if(process.env.DROP==='witness'){witness.paths=[];witness.tuples=[];witness.typed=[];witness.live=[];witness.code=[];delete witness.base;}if(process.env.DROP==='code')witness.code=[];if(process.env.DROP==='live')witness.live=[];const original=witnessCount%25===0&&!process.env.DROP?JSON.stringify(witness):undefined;const columns=columnarWitnessV1(witness,table);if(original!==undefined){const again=JSON.stringify(columns,(k,v)=>k==='base'&&v&&typeof v==='object'?0:v),was=JSON.stringify(witness,(k,v)=>k==='base'&&v&&typeof v==='object'?0:v);if(again!==was)throw new Error('witness json differs at '+key);checked++;}kept={...extra,witness:columns};witnessCount++;columnBytes+=columns.residentBytes?.()??0;if(samples.length<3&&columns.typed.length>0)samples.push(JSON.stringify(columns.typed.at(0)).slice(0,100));}
  if(process.env.DROP2==='extra')kept=null;records.set(key,{key,name,kind,digest:rowDigest,edges:process.env.DROP2==='edges'?[]:Object.freeze([...edges]),extra:kept});
 }
 const loaded=live();
 const check=[...records.values()].find(r=>r.extra?.witness?.paths?.length>0)?.extra.witness;
 console.log(JSON.stringify({mode,graphMegabytes:+(loaded-base).toFixed(1),checkedWitnesses:checked,columnsMegabytes:+(columnBytes/1048576).toFixed(1),nodes:records.size,witnesses:witnessCount,distinctStrings:table.size,tableResidentMegabytes:+(table.residentBytes()/1048576).toFixed(1),baseWitnesses:bases.length,roundTripPath:check?.paths?.at(0)===JSON.parse(JSON.stringify(check?.paths??[]))[0],samples}));
 table.close({remove:true});rmSync(work,{recursive:true,force:true});
}
