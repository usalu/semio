import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {join,sep} from "node:path";
import {pathToFileURL} from "node:url";
const build="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
const samples=[[],[]],load=(root,name)=>import(pathToFileURL(join(root,build,name,"🟨️.mjs")).href);
const readers=await Promise.all(process.argv.slice(2).map(async root=>{
 const owner="🕸️graph/📥️inference/🧶️bun-lock",file=join(root,build,owner,"🟨️.mjs");
 const live=pathToFileURL(join(process.cwd(),build,owner,"🟨️.mjs"));
 const source=readFileSync(file,"utf8").replace(/from "(\.[^"]+)"/g,(_,name)=>'from "'+new URL(name,live).href+'"');
 const locks=await import("data:text/javascript;base64,"+Buffer.from(source).toString("base64")),obs=await load(process.cwd(),"👁️observation");
 locks.wire({coordinates:{buildPath:path=>path.split(sep).join("/")}});
 return ()=>obs.withObservationRoundV1(()=>{
  let hashes=[];
  for(let i=0;i<80;i++){obs.observeDetachedSyncV1(()=>locks.readBunLockGraph(process.cwd()));hashes.push(locks.bunLockCacheHash());}
  assert.equal(new Set(hashes).size,1);return hashes[0];
 });
}));
let expected;
for(let i=0;i<5;i++)for(const j of i%2?[1,0]:[0,1]){
 const start=performance.now(),digest=readers[j]();samples[j].push(performance.now()-start);
 if(expected===undefined)expected=digest;else assert.equal(digest,expected);
}
console.log(JSON.stringify({consumers:80,medianMs:samples.map(times=>times.sort((a,b)=>a-b)[2]),digest:expected}));
