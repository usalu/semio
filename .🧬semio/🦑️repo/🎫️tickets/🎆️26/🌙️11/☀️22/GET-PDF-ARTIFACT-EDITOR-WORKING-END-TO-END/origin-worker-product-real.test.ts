import { mkdtemp, mkdir, writeFile, readFile, rm } from "node:fs/promises";
import { createRequire } from "node:module";
import { fileURLToPath, pathToFileURL } from "node:url";
import { dirname, join, resolve } from "node:path";
import { spawnSync } from "node:child_process";
import assert from "node:assert/strict";
import { originWorkerVitePlugin } from "./origin-worker-product-source";
const ORIGIN_WORKER_PATH="/semio-origin-worker.js";
const ticket=fileURLToPath(new URL(".",import.meta.url)), repoRoot=resolve(ticket,"../../../../../../.."), require=createRequire(join(repoRoot,"package.json"));
const { build }=await import(pathToFileURL(require.resolve("vite")).href);
const lexer=await import(pathToFileURL(require.resolve("es-module-lexer")).href);await lexer.init;
const { semioViteBuild }=await import(pathToFileURL(join(repoRoot,"🧰️framework/🔨️modules/🖱️ui/🎨️styling/🏗️builder/🌐️vite/🎚️mode/🟦️.ts")).href);
const worker=join(repoRoot,"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/👷️service-worker/🟦️.ts");
const fixture=JSON.parse(await readFile(join(repoRoot,"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/🧪️tests/🧫️fixtures/🗄️store/🔣️.json"),"utf8"));
const temp=await mkdtemp(join(ticket,"🗑️generated","real-vite-test-")),site=join(temp,"site");
try {
 await mkdir(site);await writeFile(join(site,"index.html"),'<script type="module" src="/main.js"></script>');
 await writeFile(join(site,"main.js"),'document.body.textContent="fixture";\n');
 for (const optimize of [false,true]) {
  const policy=semioViteBuild(undefined,{optimize,sourceMap:false});
  const result=await build({configFile:false,root:site,base:"/",logLevel:"silent",plugins:[originWorkerVitePlugin(worker, ORIGIN_WORKER_PATH)],build:{...policy,write:false,emptyOutDir:false,rollupOptions:{...policy.rollupOptions,output:{entryFileNames:"assets/[name]-[hash].js",chunkFileNames:"assets/[name]-[hash].js"}}}});
  assert.ok(!Array.isArray(result));const out=result.output,entry=out.find((x:any)=>x.fileName===ORIGIN_WORKER_PATH.slice(1));assert.ok(entry&&entry.type==="chunk"&&entry.isEntry);assert.equal(entry.facadeModuleId,worker);
  const size=out.filter((x:any)=>x.type==="chunk").reduce((n:number,x:any)=>n+Buffer.byteLength(x.code),0);assert.ok(size<8*1024*1024,`fixture output exceeds 8 MiB: ${size}`);
  const byName=new Map(out.map((x:any)=>[x.fileName,x]));const seen=new Set<string>(),modules=new Set<string>();
  function visit(name:string){if(seen.has(name))return;seen.add(name);const chunk:any=byName.get(name);assert.ok(chunk&&chunk.type==="chunk",`missing worker dependency ${name}`);for(const id of Object.keys(chunk.modules))modules.add(id);const [imports]=lexer.parse(chunk.code);for(const item of imports){if(item.d===-2)continue;assert.ok(item.n,"nonliteral worker import");const path=new URL(item.n,"https://example.test/"+name);assert.equal(path.origin,"https://example.test");assert.ok(byName.has(path.pathname.slice(1)),`unowned ${item.n}`);}for(const child of [...chunk.imports,...chunk.dynamicImports])visit(child)}
  visit(entry.fileName);assert.ok([...modules].some(x=>x.endsWith("/👷️service-worker/🟦️.ts")));assert.ok(![...modules].some(x=>/node_modules\/(react-dom|electron)\//.test(x)),"worker graph contains window-only runtime");
  const dir=join(temp,optimize?"release":"prototype");await mkdir(dir);await writeFile(join(dir,"package.json"),'{"type":"module"}');for(const item of out){if(item.type!=="chunk")continue;const path=join(dir,item.fileName);await mkdir(dirname(path),{recursive:true});await writeFile(path,item.code)}
  const checker=`import fs from 'node:fs';if('window' in globalThis||'document' in globalThis)throw Error('unexpected browser window');const f=JSON.parse(fs.readFileSync(0,'utf8')),b=f.bundles.noteB,record=f.records.noteB,manifest=JSON.parse(b.manifestUtf8),h={},entries=new Map(),base='https://fixture.invalid/_semio/plugin-module-store/v1';for(const file of manifest.files)entries.set(base+'/blob/'+file.sha256,new Response(Buffer.from(b.contents[file.path],'hex')));entries.set(base+'/manifest/'+record.entry.bundleSha256,new Response(b.manifestUtf8));entries.set(base+'/record/'+record.generationId+'/'+record.entry.bundleSha256,new Response(JSON.stringify(record)));globalThis.addEventListener=(name,fn)=>{h[name]=fn};globalThis.location=new URL('https://fixture.invalid/');globalThis.caches={open:async()=>({match:async url=>entries.get(url)?.clone(),delete:async url=>entries.delete(url)})};await import(process.argv[1]);for(const n of ['install','activate','fetch'])if(typeof h[n]!=='function')throw Error('missing '+n);const url='https://fixture.invalid/_semio/plugin-modules/'+record.generationId+'/'+record.entry.bundleSha256+'/'+record.entry.entry.split('/').map(encodeURIComponent).join('/');async function ask(){let answer;h.fetch({request:new Request(url),respondWith:p=>answer=p});if(!answer)throw Error('typed route not claimed');return await answer}let r=await ask();if(r.status!==200||(await r.text())!==Buffer.from(b.contents[record.entry.entry],'hex').toString('utf8'))throw Error('wrong typed response');const selected=manifest.files.find(x=>x.path===record.entry.entry);entries.set(base+'/blob/'+selected.sha256,new Response('tampered'));r=await ask();if(r.status!==404||(await r.json()).error!=='plugin-module-store.corrupt')throw Error('tamper not rejected');let unrelated=false;h.fetch({request:new Request('https://fixture.invalid/documents/user.pdf'),respondWith:()=>{unrelated=true}});if(unrelated)throw Error('claimed document');let foreign=false;h.fetch({request:new Request('https://other.invalid/_semio/plugin-modules/a/b/x.js'),respondWith:()=>{foreign=true}});if(foreign)throw Error('claimed foreign origin');console.log('typed fixture, corruption and exclusions passed');`;
  const run=spawnSync("node",["--input-type=module","-e",checker,pathToFileURL(join(dir,entry.fileName)).href],{input:JSON.stringify(fixture),encoding:"utf8",timeout:15000,maxBuffer:1024*1024});assert.equal(run.status,0,run.stderr);
  console.log(JSON.stringify({profile:optimize?"optimized":"prototype",entry:entry.fileName,outputBytes:size,workerChunks:[...seen],workerModules:modules.size,windowDefined:false,check:run.stdout.trim()}));
 }
} finally { await rm(temp,{recursive:true,force:true}); }
