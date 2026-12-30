import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstat,readdir} from "node:fs/promises";
import {join,resolve} from "node:path";

const [directory,expected]=process.argv.slice(2);
assert.ok(directory && expected && /^[a-f0-9]{64}$/u.test(expected));
const root=resolve(directory), receiptName=".ifc-poc.json";
assert.ok((await lstat(root)).isDirectory());
const sha=(body:Uint8Array)=>createHash("sha256").update(body).digest("hex");
const receipt=await Bun.file(join(root,receiptName)).bytes();
assert.equal(sha(receipt),expected);
const manifest=JSON.parse(new TextDecoder().decode(receipt));
assert.equal(manifest.version,1);
assert.equal(manifest.build,"ifc-proof-of-concept");
assert.equal(manifest.files.length,8);
const assets=new Map<string,{body:Uint8Array;type:string}>();
for(const row of manifest.files){
  assert.match(row.path,/^[A-Za-z0-9][A-Za-z0-9_.-]*$|^[.]nojekyll$/u);
  assert.ok(!assets.has(row.path));
  const path=join(root,row.path);
  assert.ok((await lstat(path)).isFile());
  const body=await Bun.file(path).bytes();
  assert.equal(sha(body),row.sha256);
  assert.equal(body.length,row.bytes);
  const type=row.path.endsWith(".js")?"text/javascript":row.path.endsWith(".html")?"text/html":"application/octet-stream";
  assets.set(row.path,{body,type});
}
assert.deepEqual((await readdir(root)).sort(),[...assets.keys(),receiptName].sort());
const server=Bun.serve({port:0,hostname:"127.0.0.1",fetch(request){
  if(request.method!=="GET"&&request.method!=="HEAD")return new Response(null,{status:405});
  const pathname=new URL(request.url).pathname;
  const asset=assets.get(pathname==="/"?"index.html":pathname.slice(1));
  if(!asset)return new Response(null,{status:404});
  return new Response(request.method==="HEAD"?null:asset.body,{headers:{"Content-Type":asset.type,"Cache-Control":"no-store"}});
}});
console.log(JSON.stringify({url:server.url.href,files:assets.size,manifest:expected}));
