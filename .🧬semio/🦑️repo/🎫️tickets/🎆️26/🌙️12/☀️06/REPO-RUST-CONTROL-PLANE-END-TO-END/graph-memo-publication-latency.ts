/** ⌛ Compares the frozen admission memo writer and the current writer on identical synthetic observations. */
import {createHash} from "node:crypto";
import {mkdtemp,readFile,rm,unlink} from "node:fs/promises";
import {dirname,join} from "node:path";
import {pathToFileURL} from "node:url";
import {strict as assert} from "node:assert";

const relative="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/🧠️admission-memo/🟦️.ts";
const roots=[process.argv[2]!,process.cwd()];
const writers=await Promise.all(roots.map(async root=>(await import(pathToFileURL(join(root,relative)).href)).writeAdmissionMemoV1));
const old=await readFile(join(roots[0]!,relative),"utf8");
assert.match(old,/await file!\.write\(buffer\);/);
const root=await mkdtemp(join(dirname(import.meta.path),"🗑️generated","memo-writer-"));
try{
 const count=134675,observations=Array.from({length:count},(_,index)=>({kind:"file",path:"/fixture/tree/layer-"+Math.floor(index/97)+"/file-"+index+".ts",fact:{size:index%527,mtime:index+2013725,mode:33188,hash:index.toString(16).padStart(64,"0")}}));
 const owners=Array.from({length:60},(_,index)=>({suffix:"owner-"+index,facts:{selected:["default","workspace"]},rows:Array.from({length:2200},(_,row)=>(index*2200+row)%count)}));
 const memo={version:2,scope:"fixture",format:"0".repeat(64),admission:{owners:owners.map(owner=>owner.suffix),files:[],targets:{},inputs:{},catalogProviders:[]},observations,owners};
 const samples:number[][]=[[],[]],digests=new Set<string>();
 const signal=new AbortController().signal;
 let size=0;
 for(let pair=0;pair<7;pair++)for(const slot of pair%2===0?[0,1]:[1,0]){
  const path=join(root,"memo.json"),began=performance.now();
  assert.equal(await writers[slot](path,memo,2**30,signal),true);
  const elapsed=performance.now()-began,file=await readFile(path);
  size=file.byteLength;digests.add(createHash("sha256").update(file).digest("hex"));
  if(pair>0)samples[slot]!.push(elapsed);
  await unlink(path);
 }
 assert.equal(digests.size,1);
 const median=(values:number[])=>{const ordered=[...values].sort((a,b)=>a-b);return (ordered[2]!+ordered[3]!)/2;};
 console.log(JSON.stringify({observations:count,owners:owners.length,bytes:size,matchingOutputs:14,medianMilliseconds:samples.map(median),samples}));
}finally{await rm(root,{recursive:true,force:true});}
