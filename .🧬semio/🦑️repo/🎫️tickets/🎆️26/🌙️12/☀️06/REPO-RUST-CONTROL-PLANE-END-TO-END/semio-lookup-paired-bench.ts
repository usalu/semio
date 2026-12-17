import {createHash} from "node:crypto";
import {mkdtemp,mkdir,rm,writeFile} from "node:fs/promises";
import {dirname,join,resolve} from "node:path";
import {pathToFileURL} from "node:url";

const ticket=import.meta.dir,rel="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio/🗄️store/🟦️.ts";
const roots=["/Users/ueli/.lv/o/3f08/c/bdd9b31b53ac",process.cwd()];
const modules=await Promise.all(roots.map(root=>import(pathToFileURL(resolve(root,rel)).href)));
const temporary=await mkdtemp(join(ticket,"🗑️generated","lk-"));
try{
 const key="a".repeat(64),task="fixture:test",entry={version:1,key,task,files:[],digest:createHash("sha256").update("[]").digest("hex")};
 const stores=modules.map(module=>new module.SemioStoreV1(join(temporary,"store")));
 const path=stores[0].entry(key);await mkdir(dirname(path),{recursive:true});await writeFile(path,JSON.stringify(entry));
 const expected=JSON.stringify(entry),values=[[],[]] as number[][];
 for(let i=0;i<10;i++)for(const store of stores)if(JSON.stringify(await store.lookup(key))!==expected)throw Error("warm lookup mismatch");
 for(let i=0;i<120;i++)for(const index of i%2?[1,0]:[0,1]){
  const start=performance.now(),got=await stores[index].lookup(key);values[index].push(performance.now()-start);
  if(JSON.stringify(got)!==expected)throw Error("lookup result mismatch");
 }
 const stats=values.map(rows=>{rows.sort((a,b)=>a-b);return {medianMs:(rows[59]+rows[60])/2,p95Ms:rows[113],minMs:rows[0],maxMs:rows[119]};});
 console.log(JSON.stringify({pairs:120,fixtureBytes:Buffer.byteLength(expected),outputsEqual:true,frozen:stats[0],live:stats[1]}));
}finally{await rm(temporary,{recursive:true,force:true});}
