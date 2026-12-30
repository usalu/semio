import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { gzipSync } from 'node:zlib';
import { verifyCandidateBinding } from './candidate-binding.mjs';
const here=dirname(fileURLToPath(import.meta.url)),generated=join(here,'..','🗑️generated');await mkdir(generated,{recursive:true});const tmp=await mkdtemp(join(generated,'candidate-binding-'));
const sha=b=>createHash('sha256').update(b).digest('hex');
async function put(root,name,value){let f=join(root,name);await mkdir(dirname(f),{recursive:true});await writeFile(f,value)}
try {
 const raw=join(tmp,'raw'),site=join(tmp,'candidate');const script=Buffer.from('export const answer = 42;'),css=Buffer.from('body{}'),core=Buffer.from('compressed raw core');const part=sha(core)+'.gzpart', wasm=Buffer.from('0061736d01000000','hex'), zipped=gzipSync(wasm), zippedPart=sha(zipped)+'.gzpart';
 await put(raw,'index.html','<script type="module" src="/assets/a.js"></script>');await put(raw,'assets/a.js',script);await put(raw,'assets/b.js','export const b = true;');await put(raw,'assets/a.css',css);await put(raw,'modules/a.core.wasm.gz.bin',core);await put(raw,'modules/b.core.wasm',wasm);
 const content={'index.html':Buffer.from('<html></html>'),'assets/a.js':Buffer.concat([Buffer.from('routes();\n'),script]),'assets/a.css':css,'assets/b.js':Buffer.from('routes();\nexport const b = true;'),['semio-parts/'+part]:core,['semio-parts/'+zippedPart]:zipped};
 content['semio-site.json']=Buffer.from(JSON.stringify({version:1,entries:['/assets/a.js'],files:[{path:'/modules/a.core.wasm.gz.bin',bytes:core.length,sha256:sha(core),encoding:'identity',parts:[{path:'/semio-parts/'+part,bytes:core.length}]},{path:'/modules/b.core.wasm',bytes:wasm.length,sha256:sha(wasm),parts:[{path:'/semio-parts/'+zippedPart,bytes:zipped.length}]}]}));
 for(const [name,bytes] of Object.entries(content))await put(site,name,bytes);
 const manifest=Buffer.from(JSON.stringify({version:1,files:Object.entries(content).sort(([a],[b])=>a.localeCompare(b)).map(([path,bytes])=>({path,bytes:bytes.length,sha256:sha(bytes)}))}));await put(site,'.semio-site.json',manifest);
 const result={version:1,variant:'nest2d',owner:'os-dev:local-site-candidate:nest2d:react',path:site,receiptSha256:sha(manifest)};
 assert.equal((await verifyCandidateBinding(raw,result,'nest2d')).checked,5);
 const cases=[['script','assets/a.js',Buffer.from('export const answer = 99;')],['asset','assets/a.css',Buffer.from('other')],['split','modules/a.core.wasm.gz.bin',Buffer.from('other')],['entry','index.html',Buffer.from('<script type="module" src="/assets/other.js"></script>')]];
 for(const [label,path,bad] of cases){const before=await readFile(join(raw,path));await put(raw,path,bad);await assert.rejects(verifyCandidateBinding(raw,result,'nest2d'),undefined,label);await put(raw,path,before)}
 const altered=Buffer.from('different();\nexport const b = true;');await put(site,'assets/b.js',altered);
 const forged={...content,'assets/b.js':altered};const alteredReceipt=Buffer.from(JSON.stringify({version:1,files:Object.entries(forged).sort(([a],[b])=>a.localeCompare(b)).map(([path,bytes])=>({path,bytes:bytes.length,sha256:sha(bytes)}))}));await put(site,'.semio-site.json',alteredReceipt);
 await assert.rejects(verifyCandidateBinding(raw,{...result,receiptSha256:sha(alteredReceipt)},'nest2d'));
 await put(site,'assets/b.js',content['assets/b.js']);await put(site,'.semio-site.json',manifest);
 await put(site,'assets/a.css','tampered');await assert.rejects(verifyCandidateBinding(raw,result,'nest2d'));
 await put(site,'assets/a.css',css);await assert.rejects(verifyCandidateBinding(raw,{...result,receiptSha256:'0'.repeat(64)},'nest2d'));
 console.log('Official candidate reader and raw binding reject altered entries, script, assets, split core, candidate bytes and receipt.');
} finally { await rm(tmp,{recursive:true,force:true}); }
