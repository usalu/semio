import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdir,readFile,readdir,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {Glob} from "bun";
import {chromium} from "playwright";
import {build} from "vite";

const workspace=process.cwd();
const ticket=import.meta.dir;
const input=join(ticket,"🗑️generated","spatial-vite-probe");
const site=join(input,"site");
const source=resolve("✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🟦️.ts");
const catalog="🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/🟦️.ts";
const plugin="🧰️framework/🔨️modules/🖱️ui/🎨️styling/🏗️builder/🌐️vite/🕸️wasm/📦️delivery/🟦️.ts";
const {frameworkOsSelectedEngineDeliveriesV1}=await import(pathToFileURL(resolve(catalog)).href);
const {managedWasmPackagesVitePluginV1}=await import(pathToFileURL(resolve(plugin)).href);
const selected=frameworkOsSelectedEngineDeliveriesV1(join(workspace,".cache/b/p/m"),{version:1,mode:"prototype",variant:"cad"});
assert.equal(selected.length,1);
const [delivery]=selected;
assert.equal(delivery.packageName,"@semio-tech/s-spatial-kernel-semio-session");
await mkdir(input,{recursive:true});
await writeFile(join(input,"index.html"),'<!doctype html><html lang="en"><title>Spatial session acceptance</title><script type="module" src="/entry.js"></script></html>');
await writeFile(join(input,"entry.js"),`
 import {SemioGeometrySession} from "probe-spatial-session";
 globalThis.verdict=(async()=>{
   const models=[{width:2,depth:3,height:4},{width:5,depth:3,height:4}];
   const sessions=models.map(()=>new SemioGeometrySession());
   const volumes=[];
   const steps=[];
   for (const [index,session] of sessions.entries()) {
     const {handle}=await session.invoke("box",models[index]);
     volumes.push((await session.invoke("volume",{shape:handle})).value);
     let count=0;
     try { await session.close({cancelled:()=>true}); }
     catch (error) { if (!String(error).includes("geometry.close-cancelled")) throw error; }
     await session.close({maximumItems:1,onProgress:receipt=>{
       if(receipt.items>1)throw Error("bounded close exceeded");
       count++;
     }});
     steps.push(count);
   }
   return {volumes,steps};
 })();
`);
await build({configFile:false,root:input,logLevel:"warn",plugins:[managedWasmPackagesVitePluginV1(selected.map(({packageName,root,entry,files,entrypoint})=>({packageName,root,entry,files,entrypoint})))],resolve:{alias:{"probe-spatial-session":source}},build:{outDir:site,emptyOutDir:true,target:"esnext",reportCompressedSize:false}});
const assets=await readdir(join(site,"assets"));
const names=assets.filter(name=>name.endsWith(".wasm"));
assert.equal(names.length,1);
const [file]=names;
const hash=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const expected=hash(await readFile(join(delivery.root,"semio_session_bg.wasm")));
assert.equal(hash(await readFile(join(site,"assets",file!))),expected);

const cache=join(workspace,".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const engine=[...new Glob("chromium_headless_shell-1248/**/*headless*shell*").scanSync({cwd:cache,onlyFiles:true})].find(candidate=>/[/\\\\](?:chrome-headless-shell|headless_shell)(?:\.exe)?$/u.test(candidate));
assert.ok(engine,"installed Chromium 1248 headless shell required");
const server=Bun.serve({hostname:"127.0.0.1",port:0,fetch(request){
 const path=new URL(request.url).pathname;
 if(path==="/")return new Response(Bun.file(join(site,"index.html")),{headers:{"Content-Type":"text/html"}});
 if(path.startsWith("/assets/")&&assets.includes(path.slice(8)))return new Response(Bun.file(join(site,path)),path.endsWith(".wasm")?{headers:{"Content-Type":"application/wasm"}}:{headers:{"Content-Type":"text/javascript"}});
 return new Response(null,{status:404});
}});
try{
 const browser=await chromium.launch({executablePath:join(cache,engine),timeout:30000});
 try{
  const page=await browser.newPage(),errors:string[]=[];
  page.on("pageerror",error=>errors.push(error.message));
  const wasmResponse=page.waitForResponse(response=>response.url().endsWith("/"+file));
  await page.goto(server.url.href,{timeout:30000});
  const response=await wasmResponse;
  assert.equal(response.status(),200);
  const browserDigest=await page.evaluate(async url=>{
   const bytes=await(await fetch(url)).arrayBuffer();
   return Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",bytes)),byte=>byte.toString(16).padStart(2,"0")).join("");
  },response.url());
  assert.equal(browserDigest,expected);
  await page.waitForFunction(()=>Boolean(Reflect.get(globalThis,"verdict")));
  const result=await page.evaluate(()=>Reflect.get(globalThis,"verdict"));
  assert.deepEqual(result.volumes,[24,60]);
  assert.deepEqual(result.steps,[2423,2423]);
  assert.deepEqual(errors,[]);
  console.log(JSON.stringify({version:browser.version(),wasmSha256:expected,...result}));
 }finally{await browser.close();}
}finally{await server.stop(true);}
