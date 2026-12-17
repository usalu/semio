import assert from "node:assert/strict";
import {basename,join,resolve} from "node:path";
const generated=join(import.meta.dir,"🗑️generated"),stem="clipboard-apng-v41-release",port=6198;
const relay=join(generated,"react-surface-preview.ts"),proofPath=join(generated,stem+"-proof.json"),webPath=join(generated,stem+"-web-proof.json"),assetRoot=join(generated,stem+"-web");
const sha=async(path:string)=>{const h=new Bun.CryptoHasher("sha256");for await(const chunk of Bun.file(path).stream())h.update(chunk);return h.digest("hex");};
const hashStream=async(stream:ReadableStream<Uint8Array>)=>{const h=new Bun.CryptoHasher("sha256");for await(const chunk of stream)h.update(chunk);return h.digest("hex");};
assert.equal(await sha(relay),"d34d623cbfc86df0f0bd34b72edbaa064627907bdcf71ece34b1eea56d5956ae","Relay changed");
const id=process.argv.find(x=>x.startsWith("--package="))?.slice("--package=".length);
if(process.argv.includes("--check")&&!id){console.log("[CLIPBOARD V4.1 RELAY] syntax and relay source verified; package proof pending");process.exit(0);}
assert(id&&/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/.test(id),"Exact successful package run required");
const dir=join(".cache/f/runs",id),record=await Bun.file(join(dir,"run.json")).json(),log=await Bun.file(join(dir,"output.log")).text();
assert.equal(record.id,id);assert.equal(record.exitCode,0);assert(record.command.includes("clipboard-apng-v41-package.ts"));assert(log.includes("[CLIPBOARD APNG V4.1] four actual scenarios completed")&&log.includes("6198"),"Successful package/browser marker missing");
const proof=await Bun.file(proofPath).json(),web=await Bun.file(webPath).json();
assert.equal(proof.candidate,"clipboard-apng-v41");assert.equal(web.candidate,proof.candidate);
assert.equal(proof.port,port);assert.equal(web.port,port);
assert.equal(resolve(proof.artifact),resolve(join(generated,stem+".wasm")));
assert.equal(web.receiptSha256,proof.receiptSha256);assert.equal(web.artifactSha256,proof.artifactSha256);
assert.equal(await sha(proof.receipt),proof.receiptSha256);assert.equal(await sha(proof.artifact),proof.artifactSha256);
const names=[".js",".core.wasm",".core2.wasm",".core3.wasm"].map(s=>"semio_hub_raster_component"+s);
assert.deepEqual(web.assets.map((x:any)=>x.name),names);
for(const asset of web.assets){assert.equal(basename(asset.name),asset.name);const f=Bun.file(join(assetRoot,asset.name));assert.equal(f.size,asset.bytes);assert.equal(await sha(join(assetRoot,asset.name)),asset.sha256,"Held asset mismatch "+asset.name);}
if(process.argv.includes("--check")){console.log("[CLIPBOARD V4.1 RELAY] verified held source, receipt and four assets; no listener",id);process.exit(0);}
const url=new URL("http://127.0.0.1:6198/?plugin=raster&example=demo");
const child=Bun.spawn(["repo","tools","exec","--light","bun","--",relay],{env:{...Bun.env,SEMIO_LANGUAGE:"en",RASTER_REACT_PREVIEW_PORT:String(port),RASTER_REACT_PREVIEW_GUEST:resolve(assetRoot)},stdin:"ignore",stdout:"pipe",stderr:"inherit"});
let output="";const reading=(async()=>{const decoder=new TextDecoder();for await(const chunk of child.stdout){const text=decoder.decode(chunk,{stream:true});output+=text;process.stdout.write(text);}})();
try{
 let ready=false;
 for(let i=0;i<80;i++){assert.equal(child.exitCode,null,"Relay failed, port may be occupied");if(output.includes("Raster React rebuilt guest preview http://127.0.0.1:6198/")){ready=true;break;}await Bun.sleep(250);}
 assert(ready,"Relay did not bind its own 6198 listener");
 const page=await fetch(url,{redirect:"error",signal:AbortSignal.timeout(6000)});assert(page.ok&&(await page.text()).includes('type="module"'));
 for(const asset of web.assets){const res=await fetch(new URL("/🔌️plugin-modules/🖨️raster/"+asset.name,url),{redirect:"error",signal:AbortSignal.timeout(10000)});assert(res.ok&&res.body);assert.equal(await hashStream(res.body),asset.sha256,"Served asset mismatch "+asset.name);}
 console.log("[CLIPBOARD V4.1 RELAY] verified persistent 6198",url.href,id);
 process.exitCode=await child.exited;
}finally{if(child.exitCode===null){child.kill();await child.exited;}await reading;}
