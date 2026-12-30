import { readFile, mkdir, writeFile, rm } from 'node:fs/promises';
import { spawnSync } from 'node:child_process';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import assert from 'node:assert/strict';
const dir=dirname(fileURLToPath(import.meta.url));
const revision=Array.from({length:32},(_,i)=>i);
const id='note-港', name='report.bin';
const descriptor=Buffer.concat([Buffer.from([1,Buffer.byteLength(id)]),Buffer.from(id),Buffer.from(revision),Buffer.from([Buffer.byteLength(name)]),Buffer.from(name)]);
const cases=[['valid',descriptor,true],['wrong-id',descriptor,false],['wrong-revision',descriptor,false],['truncated',descriptor.subarray(0,-1),false],['trailing',Buffer.concat([descriptor,Buffer.from([0])]),false],['bad-version',Buffer.concat([Buffer.from([2]),descriptor.subarray(1)]),false],['path',Buffer.concat([descriptor.subarray(0,descriptor.length-name.length-1),Buffer.from([4]),Buffer.from('../x')]),false]];
for(const [label,bytes,expected] of cases){const rid=label==='wrong-id'?'other':id;const rev=label==='wrong-revision'?revision.map((v,i)=>i===31?255:v):revision;let pos=1;let result=false;try{const n=bytes[pos++];const actual=bytes.subarray(pos,pos+n).toString('utf8');pos+=n;const r=bytes.subarray(pos,pos+32);pos+=32;const size=bytes[pos++];const filename=bytes.subarray(pos).toString('utf8');result=bytes[0]===1&&actual===rid&&r.equals(Buffer.from(rev))&&size===bytes.length-pos&&size>0&&!/[\/\\\x00-\x1f]/.test(filename)&&filename!=='.'&&filename!=='..';}catch{}assert.equal(result,expected,label)}
const guard=await readFile(join(dir,'selected-media-wgpu-guard.rs'),'utf8');
const rows=cases.map(([label,bytes,expected])=>{const rid=label==='wrong-id'?'other':id;const rev=label==='wrong-revision'?revision.map((v,i)=>i===31?255:v):revision;return '('+JSON.stringify(label)+',vec!['+[...bytes].join(',')+'],'+JSON.stringify(rid)+',['+rev.join(',')+'],'+expected+')'});
const source=guard+'\nfn main(){ for (name, data, id, revision, expected) in vec!['+rows.join(',')+'] { assert_eq!(selected_filename(&data,id,&revision).is_some(),expected,"{}",name); } println!("7 descriptor vectors matched independent JS oracle"); }';
const out=join(dir,'🗑️generated','wgpu-guard');await mkdir(out,{recursive:true});try{const file=join(out,'main.rs'),bin=join(out,'guard');await writeFile(file,source);const built=spawnSync('rustup',['run','nightly-2026-07-20','rustc','--edition=2021',file,'-o',bin],{encoding:'utf8'});if(built.status!==0)throw Error(built.stderr||built.error);const run=spawnSync(bin,[],{encoding:'utf8'});if(run.status!==0)throw Error(run.stderr||run.error);process.stdout.write(run.stdout)}finally{await rm(out,{recursive:true,force:true})}
