import {test} from 'node:test';
import assert from 'node:assert/strict';
import {mkdtemp,writeFile,rm,symlink} from 'node:fs/promises';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {reconcileCompressedAttachment} from './compressed-attachment-evidence.mjs';
import {plan,jobEnvironment} from './static-acceptance-plan.mjs';
import {validateJobEvidence,readJobEvidence} from './acceptance-evidence.mjs';
const args=['--site','candidate','--run','compressed','--gates','compressed-attachment'];
const checkpoints = mode => (mode==='cancel'
 ? ['picker-requested','picker-ready','file-selected','cancel-visible','cancel-click-completed','cancel-notice','prior-rows-verified','prior-save-verified']
 : ['open-requested','open-notice','attachment-visible','download-event','download-saved','save-verified'])
 .map((name,atMs)=>({name,atMs}));

test('compressed cohort is opt-in and requires a seal',()=>{
 assert.throws(()=>plan(args),/seal/);const jobs=plan([...args,'--site-seal','seal.json']).jobs;
 assert.equal(jobs.length,1);assert.equal(jobs[0].name,'compressed-attachment');assert.equal(jobs[0].script,'compressed-attachment-journey.ts');assert.deepEqual(jobs[0].args,[]);
 assert.equal(plan(['--site','candidate','--run','default']).jobs.some(x=>x.name==='compressed-attachment'),false);
 const env=jobEnvironment(jobs[0],{PDF_PANE_URL:'foreign',PDF_JOURNEY_OUT:'foreign',PDF_SELECTED_ATTACHMENT_MODE:'small'},'http://127.0.0.1:123/','job','fixtures');
 assert.equal(env.PDF_PANE_URL,'http://127.0.0.1:123/');assert.equal(env.PDF_SELECTED_ATTACHMENT_MODE,undefined);
});
test('cohort rejects missing, duplicate, foreign or failed identity and unowned artifacts',async()=>{
 const job=plan([...args,'--site-seal','seal.json']).jobs[0];
 const rows=[];for(const locale of ['en','de'])for(const mode of ['small','large','cancel']){rows.push({step:locale+': compressed attachment '+mode,pass:true,evidence:{phase:'complete',error:'',mode,progress:[],checkpoints:checkpoints(mode)}});rows.push({step:locale+' compressed attachment '+mode+': no console errors beyond known noise',pass:true,evidence:{faults:[],intended:[]}})}
 assert.equal(validateJobEvidence(job,rows).pass,true);assert.equal(validateJobEvidence({...job,name:'other'},rows).pass,false);assert.equal(validateJobEvidence({...job,args:['en-small']},rows).pass,false);
 for(const change of [x=>x.pop(),x=>x.push(structuredClone(x[0])),x=>x[0].step='fr: compressed attachment small',x=>x[0].pass=false,x=>x[0].evidence.mode='large',x=>x[0].evidence.progress=Array(201).fill({atMs:0,text:['visible']}),x=>x[1].evidence.faults.push('fault')]){const bad=structuredClone(rows);change(bad);assert.equal(validateJobEvidence(job,bad).pass,false)}
 const root=await mkdtemp(join(fileURLToPath(new URL('./🗑️generated/',import.meta.url)),'compressed-gate-'));try{const d=join(root,job.name);await (await import('node:fs/promises')).mkdir(d);await writeFile(join(d,'journey.json'),JSON.stringify(rows));assert.equal((await readJobEvidence(root,job)).pass,false);await symlink('/tmp',join(d,'compressed-attachment-fixtures'));assert.equal((await readJobEvidence(root,job)).pass,false)}finally{await rm(root,{recursive:true,force:true})}
});

test('local reconciliation requires immutable artifacts and exact cohort receipt',async()=>{
 const root=await mkdtemp(join(fileURLToPath(new URL('./🗑️generated/',import.meta.url)),'compressed-reconcile-'));const mkdir=(await import('node:fs/promises')).mkdir;
 try {const fixtures=join(root,'compressed-attachment-fixtures');await mkdir(fixtures);const files=[join(root,'journey.json'),join(fixtures,'small.pdf'),join(fixtures,'large.pdf')];for(const locale of ['en','de']){for(const mode of ['small','large'])files.push(join(root,locale+'-compressed-'+mode+'.bin'),join(root,locale+'-compressed-'+mode+'-saved.pdf'));files.push(join(root,locale+'-compressed-cancel-previous.pdf'))}for(const file of files)await writeFile(file,'local');
 const reports=[];for(const locale of ['en','de'])for(const mode of ['small','large','cancel'])reports.push({locale,mode});const receipt=JSON.stringify({schema:'semio.pdf.compressed-attachment-evidence/v1',reports});let called=0;
 const run=async(command,args)=>{called++;assert.equal(command,'repo');assert.ok(args.includes('reconcile'));if(!process.env.PDF_ACCEPTANCE_PYTHON)assert.ok(args.includes('--offline'));return {stdout:receipt}};
 assert.equal((await reconcileCompressedAttachment(root,run)).reports.length,6);assert.equal(called,1);
 await assert.rejects(()=>reconcileCompressedAttachment(root,async()=>({stdout:JSON.stringify({schema:'semio.pdf.compressed-attachment-evidence/v1',reports:reports.slice(1)})})),/invalid/);
 await assert.rejects(()=>reconcileCompressedAttachment(root,async()=>{await writeFile(files[1],'tampered');return {stdout:receipt}}),/changed/);
 } finally {await rm(root,{recursive:true,force:true})}
});

test('timestamped visible checkpoints reject missing, reordered or malformed evidence',()=>{
 const job=plan([...args,'--site-seal','seal.json']).jobs[0],rows=[];
 for(const locale of ['en','de'])for(const mode of ['small','large','cancel']){
  rows.push({step:locale+': compressed attachment '+mode,pass:true,evidence:{phase:'complete',error:'',mode,progress:[{atMs:1,text:['visible task']}],checkpoints:checkpoints(mode)}});
  rows.push({step:locale+' compressed attachment '+mode+': no console errors beyond known noise',pass:true,evidence:{faults:[],intended:[]}});
 }
 assert.equal(validateJobEvidence(job,rows).pass,true);
 for(const change of [
  x=>x[0].evidence.checkpoints.pop(),
  x=>x[0].evidence.checkpoints[1].name='open-requested',
  x=>x[0].evidence.checkpoints[1].atMs=-1,
  x=>x[0].evidence.checkpoints[1].atMs=Number.NaN,
  x=>x[0].evidence.checkpoints[2].atMs=0.5,
  x=>x[0].evidence.progress[0].atMs=-1,
  x=>x[0].evidence.progress[0].text=[],
  x=>x[4].evidence.checkpoints[3].name='decoder-started',
 ]){const altered=structuredClone(rows);change(altered);assert.equal(validateJobEvidence(job,altered).pass,false)}
});

test('neutral checkpoint vectors match independent AJV schema',async()=>{
 const {createRequire}=await import('node:module'),{readFile}=await import('node:fs/promises');
 const Ajv=createRequire(import.meta.url)('ajv'),ajv=new Ajv({$data:true});
 const schema=JSON.parse(await readFile(new URL('./compressed-checkpoint-schema.json',import.meta.url),'utf8'));
 const cases=JSON.parse(await readFile(new URL('./compressed-checkpoint-cases.json',import.meta.url),'utf8')),validate=ajv.compile(schema);
 const job=plan([...args,'--site-seal','seal.json']).jobs[0],rows=[];
 for(const locale of ['en','de'])for(const mode of ['small','large','cancel']){
  rows.push({step:locale+': compressed attachment '+mode,pass:true,evidence:{phase:'complete',error:'',mode,progress:[],checkpoints:checkpoints(mode)}});
  rows.push({step:locale+' compressed attachment '+mode+': no console errors beyond known noise',pass:true,evidence:{faults:[],intended:[]}});
 }
 for(const item of cases){
  const copy=structuredClone(rows);Object.assign(copy[0].evidence,item.value);
  assert.equal(validate(item.value),item.valid,item.name+' schema');
  assert.equal(validateJobEvidence(job,copy).pass,item.valid,item.name+' cohort');
 }
});
