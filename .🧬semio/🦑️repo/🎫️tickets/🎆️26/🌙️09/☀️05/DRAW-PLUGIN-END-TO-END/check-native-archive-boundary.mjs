import {resolve,dirname,join} from 'node:path';
import {fileURLToPath} from 'node:url';
const ticket=dirname(fileURLToPath(import.meta.url)),input=process.argv[2] ?? join(ticket,'native-archive-export.DRAFT.patch');
const overlay=new Map(input.endsWith('.json') ? Object.entries(await Bun.file(input).json()) : []);
const diff=input.endsWith('.json') ? '' : await Bun.file(input).text();
for(const record of diff.split(/^--- /m).slice(1)){
 const lines=record.split('\n'),path=resolve(lines[0]==='/dev/null'?lines[1].slice(6):lines[0].slice(2));let source=await Bun.file(path).exists()?await Bun.file(path).text():'';
 for(const hunk of lines.slice(2).join('\n').split(/^@@ [^\n]*\n/m).slice(1)){
  const rows=hunk.split('\n').filter(line=>line.startsWith(' ')||line.startsWith('-')||line.startsWith('+'));
  const before=rows.filter(line=>!line.startsWith('+')).map(line=>line.slice(1)).join('\n'),after=rows.filter(line=>!line.startsWith('-')).map(line=>line.slice(1)).join('\n');
  if(!before){if(source)throw Error('new source exists '+path);source=after+'\n'}else{if(source.split(before).length!==2)throw Error('changed source '+path);source=source.replace(before,after)}
 }overlay.set(path,source);
}
const {readRustSourceClosureV1}=await import(resolve('🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts'));
const base='🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/';
for(const crate of ['📂️shell-doc-open','🪢️program-bridge','🔀️shell-actions','🏊️kernel-pool','🪝️shell-window-actions']){
 const root=resolve(base+crate+'/🦀️.rs'),manifest=resolve(base+crate+'/📦️packages/🦀️rust');
 const rows=await readRustSourceClosureV1([root],process.cwd(),[],async p=>{if(overlay.has(p))return new TextEncoder().encode(overlay.get(p));const f=Bun.file(p);return await f.exists()?new Uint8Array(await f.arrayBuffer()):null},{manifestDirectory:manifest,generated:()=>{}},undefined,false);
 const bytes=rows.reduce((n,row)=>n+row.bytes,0),lines=rows.reduce((n,row)=>n+row.activeLines,0);console.log(JSON.stringify({crate,files:rows.length,bytes,lines,headroom:262144-bytes}));if(rows.length>32||bytes>262144||lines>4000)process.exitCode=1;
}
