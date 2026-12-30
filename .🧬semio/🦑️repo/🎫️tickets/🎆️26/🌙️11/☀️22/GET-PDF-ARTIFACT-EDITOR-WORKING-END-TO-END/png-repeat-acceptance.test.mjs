import {test} from 'node:test';
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdir,mkdtemp,writeFile,rm} from 'node:fs/promises';
import {join} from 'node:path';
import {plan} from './static-acceptance-plan.mjs';
import {readJobEvidence,validateJobEvidence} from './acceptance-evidence.mjs';
const hash=b=>({bytes:b.length,sha256:createHash('sha256').update(b).digest('hex')});
test('sealed bilingual PNG evidence binds fixture and unique ordered ZIP',async()=>{
 const args=['--site','candidate','--run','sample','--gates','png-repeat'];assert.throws(()=>plan(args));const jobs=plan([...args,'--site-seal','seal']).jobs;assert.deepEqual(jobs.map(x=>x.name),['png-repeat-en','png-repeat-de']);
 const root=await mkdtemp(join(import.meta.dirname,'🗑️generated','png-accept-'));try{for(const job of jobs){let locale=job.args[0],dir=join(root,job.name),pdf=Buffer.from('fixture'),zip=Buffer.from('zip');await mkdir(dir);let rows=[{step:locale+': repeated PNG export',pass:true,evidence:{phase:'complete',error:'',opened:true,fixture:{pages:2,...hash(pdf)},result:{entries:['page-2.png','page-1.png','page-2-2.png'],pixels:[[2,2,'a'.repeat(64)],[2,2,'b'.repeat(64)],[2,2,'a'.repeat(64)]],...hash(zip)}}},{step:locale+' repeated PNG export: no console errors beyond known noise',pass:true,evidence:{faults:[]}}];await writeFile(join(dir,locale+'-png-repeat.pdf'),pdf);await writeFile(join(dir,locale+'-png-repeat.zip'),zip);await writeFile(join(dir,'journey.json'),JSON.stringify(rows));assert.equal((await readJobEvidence(root,job)).pass,true);let bad=structuredClone(rows);bad[0].evidence.result.entries[2]='page-2.png';assert.equal(validateJobEvidence(job,bad).pass,false);await writeFile(join(dir,locale+'-png-repeat.zip'),Buffer.from('bad'));assert.equal((await readJobEvidence(root,job)).pass,false)}}finally{await rm(root,{recursive:true,force:true})}
});
