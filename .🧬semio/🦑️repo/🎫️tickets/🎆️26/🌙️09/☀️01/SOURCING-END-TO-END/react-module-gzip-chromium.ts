import { strict as assert } from 'node:assert';
import { createHash } from 'node:crypto';
import { createServer } from 'node:http';
import { mkdtempSync,mkdirSync,writeFileSync,rmSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { chromium } from 'playwright';
import { staticDirMountVitePlugins } from '../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎨️styling/🏗️builder/🌐️vite/🟦️.ts';
import { reactModuleDeliveryV1 } from '../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/🗜️module-delivery/🟦️.ts';

const root=mkdtempSync(join(tmpdir(),'semio-react-wasm-'));const plugin='/🔌️plugin-modules',extension='/🧩️extension-modules',route=plugin+'/fixture';
const payloadSize=1048576;let n=payloadSize;const leb:number[]=[];do{let byte=n&127;n>>>=7;if(n)byte|=128;leb.push(byte)}while(n);
const bytes=Buffer.concat([Buffer.from([0,97,115,109,1,0,0,0,0,...leb,0]),Buffer.alloc(payloadSize-1)]);
assert.ok(WebAssembly.validate(bytes));const expected=createHash('sha256').update(bytes).digest('hex');mkdirSync(join(root,'fixture'));writeFileSync(join(root,'fixture','asset.wasm'),bytes);
const handlers:any[]=[];const fake={middlewares:{use:(f:any)=>handlers.push(f)}};for(const p of staticDirMountVitePlugins(root,[{kind:'static-dir',route,root:'fixture'}],s=>reactModuleDeliveryV1('serve','react',plugin,extension,['fixture'],s.route)))if(p.apply!=='build')p.configureServer!(fake as any);
const sw="self.addEventListener('install',e=>e.waitUntil(self.skipWaiting()));self.addEventListener('activate',e=>e.waitUntil(self.clients.claim()));self.addEventListener('fetch',e=>{if(new URL(e.request.url).pathname.endsWith('/asset.wasm'))e.respondWith((async()=>{const r=await fetch(e.request);const c=await self.clients.get(e.clientId);c?.postMessage({kind:'seen',encoding:r.headers.get('content-encoding')});return r})())});";
const server=createServer((req,res)=>{Object.defineProperty(req.socket,'remoteAddress',{value:'192.0.2.1',configurable:true});if(req.url==='/'){res.setHeader('content-type','text/html');res.end('<!doctype html><title>wasm test</title>');return}if(req.url==='/sw.js'){res.setHeader('content-type','text/javascript');res.end(sw);return}let i=0;const next=()=>{const f=handlers[i++];if(f)f(req,res,next);else{res.statusCode=404;res.end()}};next()});
let browser:Awaited<ReturnType<typeof chromium.launch>>|undefined;
try{await new Promise<void>(r=>server.listen(0,'127.0.0.1',r));const address=server.address();if(!address||typeof address==='string')throw Error('missing port');browser=await chromium.launch({headless:true});const page=await browser.newPage();await page.goto('http://127.0.0.1:'+address.port+'/');const asset=route+'/asset.wasm';
 const check=async()=>page.evaluate(async asset=>{const response=await fetch(asset,{cache:'no-store'});const copy=response.clone();await WebAssembly.compileStreaming(response);const bytes=await copy.arrayBuffer();const digest=Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256',bytes))).map(v=>v.toString(16).padStart(2,'0')).join('');return{status:copy.status,encoding:copy.headers.get('content-encoding'),length:bytes.byteLength,digest}},asset);
 const direct=await check();assert.equal(direct.status,200);assert.equal(direct.encoding,'gzip');assert.equal(direct.length,bytes.length);assert.equal(direct.digest,expected);
 await page.evaluate(async()=>{await navigator.serviceWorker.register('/sw.js');await navigator.serviceWorker.ready});await page.reload();await page.waitForFunction(()=>!!navigator.serviceWorker.controller);await page.evaluate(()=>{(window as any).seen=[];navigator.serviceWorker.addEventListener('message',e=>(window as any).seen.push(e.data))});const controlled=await check();await page.waitForFunction(()=>((window as any).seen??[]).some((x:any)=>x.kind==='seen'&&x.encoding==='gzip'));assert.deepEqual(controlled,direct);console.log(JSON.stringify({pass:true,bytes:bytes.length,sha256:expected,direct,controlled}));
}finally{await browser?.close();await new Promise<void>(r=>server.close(()=>r()));rmSync(root,{recursive:true,force:true})}
