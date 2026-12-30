import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {validateJobEvidence} from './acceptance-evidence.mjs';
const spec=JSON.parse(readFileSync(new URL('./reload-large-evidence-spec.json',import.meta.url)));
for (const [size,expected] of Object.entries(spec.fixtures)) test('large evidence '+size,()=>{
 const job={name:'large-'+size,script:'sweep-reload-large.ts',args:[size],env:{}};
 const source={bytes:expected.minBytes,sha256:'a'.repeat(64),pages:1,images:expected.images,sampleSha256:expected.sampleSha256};
 const witness={schema:spec.schema,fixture:size,source,saved:{bytes:42,sha256:'b'.repeat(64),pages:1},markers:['Edit one','Edit two'],readers:['pymupdf','pypdf']};
 const evidence={size,fileBytes:source.bytes,phase:'complete',edit:true,opensWithEdit:true,furtherEdit:true,largestStored:1,storedBytesAfterReload:{key:1},saved:{ok:true,witness},refused:[],faults:[]};
 const rows=[{step:'reload '+size+': opens after a reload with the edit, takes another and saves',pass:true,evidence}];
 assert.equal(validateJobEvidence(job,rows).pass,true);
 for(const mutate of [r=>r[0].evidence.size='3m-bad',r=>r[0].evidence.phase='reload',r=>r[0].evidence.fileBytes++,r=>r[0].evidence.saved.witness.source.sampleSha256='f'.repeat(64),r=>r[0].evidence.saved.witness.source.sha256='bad',r=>r[0].evidence.saved.witness.saved.sha256='a'.repeat(64),r=>r[0].evidence.saved.witness.readers=['pypdf'],r=>r[0].evidence.saved.witness.markers=['Edit one'],r=>r[0].evidence.refused=['failure'],r=>r[0].evidence.storedBytesAfterReload={},r=>r[0].evidence.saved.ok=false]){
  const bad=structuredClone(rows);mutate(bad);assert.equal(validateJobEvidence(job,bad).pass,false);
 }
 assert.equal(validateJobEvidence(job,[{step:'restore',pass:true}]).pass,false);
 assert.equal(validateJobEvidence({...job,name:'large-wrong'},rows).pass,false);
});
test('previous generic reader accepted false large evidence',async()=>{
 const current=readFileSync(new URL('./acceptance-evidence.mjs',import.meta.url),'utf8');
 const start=current.indexOf('  if (job.script === "sweep-reload-large.ts") {');
 const end=current.indexOf('  if (job.script === "acro-widget-journey.ts") {',start);
 assert.ok(start>=0&&end>start);
 const previous=(current.slice(0,start)+current.slice(end)).replace(/from "(\.\/[^"]+)"/gu,(_,relative)=>'from "'+new URL(relative,import.meta.url).href+'"');
 const old=await import('data:text/javascript;base64,'+Buffer.from(previous).toString('base64'));
 const job={name:'large-1200k',script:'sweep-reload-large.ts',args:['1200k'],env:{}};
 const fake=[{step:'restore',pass:true}];
 assert.equal(old.validateJobEvidence(job,fake).pass,true);
 assert.equal(validateJobEvidence(job,fake).pass,false);
});
