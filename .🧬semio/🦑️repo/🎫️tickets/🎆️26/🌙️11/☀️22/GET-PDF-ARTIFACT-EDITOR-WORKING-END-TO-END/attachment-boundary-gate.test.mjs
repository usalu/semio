import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdtemp, mkdir, writeFile, rm } from 'node:fs/promises';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { plan, jobEnvironment } from './static-acceptance-plan.mjs';
import { readJobEvidence, validateJobEvidence } from './acceptance-evidence.mjs';
const sha = data => createHash('sha256').update(data).digest('hex');
const source = Buffer.from('source'), output = Buffer.from('output'), download = Buffer.from([115,104,111,114,116,0,255]);
const proof = (data, count) => ({readers:['pymupdf','pypdf'],longKeyBytes:513,descriptionBytes:605,attachmentCount:count,bytes:data.length,sha256:sha(data)});
const rows = locale => [{step:locale+': attachment boundary isolation and custody',pass:true,evidence:{phase:'complete',guard:true,added:true,rows:{long:0,short:1},source:proof(source,2),readers:proof(output,3),bytes:output.length,download:{bytes:download.length,sha256:sha(download)}}},{step:locale+' attachment boundary: no console errors beyond known noise',pass:true,evidence:{faults:[],intended:[]}}];
test('optional locale-bound sealed planning strips ambient overrides',()=>{
 const args=['--site','candidate','--run','boundary','--gates','attachment-boundary'];assert.throws(()=>plan(args));
 const {jobs}=plan([...args,'--site-seal','seal.json']);assert.deepEqual(jobs.map(x=>x.name),['attachment-boundary-en','attachment-boundary-de']);
 assert.ok(!plan(['--site','candidate','--run','default']).jobs.some(x=>x.name.startsWith('attachment-boundary')));
 for(const job of jobs){assert.equal(job.script,'sweep-attachment-boundary.ts');const env=jobEnvironment(job,{PATH:'/bin',PDF_PANE_URL:'bad',PDF_STEP_DEADLINE_MS:'1'},'http://127.0.0.1:99/','boundary/'+job.name,'/fixtures');assert.equal(env.PDF_PANE_URL,'http://127.0.0.1:99/');assert.equal(env.PDF_STEP_DEADLINE_MS,undefined);}
});
test('evidence binds both readers, operations and retained files',async()=>{
 const root=await mkdtemp(join(fileURLToPath(new URL('./🗑️generated/',import.meta.url)),'boundary-gate-'));
 try { for(const locale of ['en','de']){const job=plan(['--site','candidate','--run','boundary','--gates','attachment-boundary','--site-seal','seal.json']).jobs.find(x=>x.args[0]===locale), v=rows(locale);assert.equal(validateJobEvidence(job,v).pass,true);
 for(const mutate of [x=>x[0].evidence.guard=false,x=>x[0].evidence.added=false,x=>x[0].evidence.source.longKeyBytes=512,x=>x[0].evidence.readers.descriptionBytes=512,x=>x[0].evidence.rows.short=0,x=>x[1].evidence.faults.push('fault'),x=>x[0].evidence.download.sha256='0'.repeat(64)]){const bad=structuredClone(v);mutate(bad);assert.equal(validateJobEvidence(job,bad).pass,false);}
 const dir=join(root,job.name);await mkdir(join(dir,'boundary-'+locale),{recursive:true});await writeFile(join(dir,'journey.json'),JSON.stringify(v));assert.equal((await readJobEvidence(root,job)).pass,false);
 await writeFile(join(dir,'boundary-'+locale,'source.pdf'),source);await writeFile(join(dir,locale+'-boundary.pdf'),output);await writeFile(join(dir,locale+'-boundary-short.bin'),download);assert.equal((await readJobEvidence(root,job)).pass,true);
 await writeFile(join(dir,locale+'-boundary.pdf'),'tamper');assert.equal((await readJobEvidence(root,job)).pass,false);
 } } finally {await rm(root,{recursive:true,force:true});}
});
