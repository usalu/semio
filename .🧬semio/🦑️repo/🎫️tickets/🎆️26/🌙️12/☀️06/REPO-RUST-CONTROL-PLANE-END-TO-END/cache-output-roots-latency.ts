/** 🌳 Compares the frozen pairwise output-root scan with the cancellable current projection. */
import {strict as assert} from "node:assert";
import {readFile} from "node:fs/promises";
import {join} from "node:path";
import {pathToFileURL} from "node:url";

const path="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio/🗄️store/🟦️.ts";
const before=await readFile(join(process.argv[2]!,path),"utf8");
assert.match(before,/filter\(\(path,_at,all\)=>!all.some\(parent=>parent!==path&&path.startsWith\(parent\+"\/"\)\)\)/u);
const {semioOutputRootsV1}=await import(pathToFileURL(join(process.cwd(),path)).href);
const duration:number[][]=[[],[]],signal=new AbortController().signal;
const paths=Array.from({length:14000},(_,i)=>"artifact/group-"+Math.floor(i/7)+"/part-"+i)
  .concat(Array.from({length:2000},(_,i)=>"artifact/group-"+i));
for(let sample=0;sample<6;sample++){
 const candidates:string[][]=[[],[]];
 for(const index of sample%2===0?[0,1]:[1,0]){
  const began=performance.now();
  candidates[index]=index===0?paths.filter((path,_at,all)=>!all.some(parent=>parent!==path&&path.startsWith(parent+"/"))):await semioOutputRootsV1(paths,signal);
  if(sample>0)duration[index]!.push(performance.now()-began);
 }
 assert.deepEqual(candidates[1],candidates[0]);
 assert.equal(candidates[1]!.length,2000);
}
console.log(JSON.stringify({paths:paths.length,roots:2000,pairs:6,medianMs:duration.map(row=>[...row].sort((a,b)=>a-b)[2]),samples:duration}));
