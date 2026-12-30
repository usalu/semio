import assert from "node:assert/strict";
import {mkdir,readFile,readdir,writeFile} from "node:fs/promises";
import {join,resolve,sep} from "node:path";
const [a,b,out]=process.argv.slice(2);
assert.ok(a&&b&&out&&resolve(out).startsWith(resolve(import.meta.dirname,"🗑️generated")+sep));
const expected=[".nojekyll","404.html","CNAME","app.js","edition-worker.js","index.html","loader.js","wall.ifc"];
assert.deepEqual((await readdir(a)).sort(),expected);
assert.deepEqual((await readdir(b)).sort(),expected);
const hash=(value:string|Uint8Array)=>new Bun.CryptoHasher("sha256").update(value).digest("hex");
const assets=await Promise.all(expected.map(async path=>{
  const data=await readFile(join(a,path));
  assert.deepEqual(data,await readFile(join(b,path)),path);
  return {path,bytes:data.length,sha256:hash(data),data};
}));
const manifest=JSON.stringify({version:1,build:"ifc-proof-of-concept",files:assets.map(({path,bytes,sha256})=>({path,bytes,sha256}))},null,2)+"\n";
await mkdir(out);
for(const {path,data} of assets)await writeFile(join(out,path),data,{flag:"wx"});
await writeFile(join(out,".ifc-poc.json"),manifest,{flag:"wx"});
console.log(JSON.stringify({pin:hash(manifest),files:assets.length,bytes:assets.reduce((sum,row)=>sum+row.bytes,0)}));
