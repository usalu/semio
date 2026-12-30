import {test} from 'node:test';
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {createRequire} from 'node:module';
import {mkdtemp,mkdir,writeFile,rm,symlink} from 'node:fs/promises';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {plan} from './static-acceptance-plan.mjs';
import {validateJobEvidence,readJobEvidence} from './acceptance-evidence.mjs';
const schema=JSON.parse(await (await import('node:fs/promises')).readFile(new URL('./ordinary-attachment-artifacts.schema.json',import.meta.url),'utf8'));
const Ajv=createRequire(import.meta.url)('ajv'),valid=new Ajv({strict:false}).compile(schema);
const bytes={source:Buffer.from('source'),original:Buffer.from('original'),added:Buffer.from('added'),initialDownload:Buffer.from('original'),addedSave:Buffer.from('added save'),removedSave:Buffer.from('removed save'),reloadSave:Buffer.from('reload save'),reopenedDownload:Buffer.from('added')};
const proof=b=>({bytes:b.length,sha256:createHash('sha256').update(b).digest('hex')});
const artifacts=Object.fromEntries(Object.entries(bytes).map(([name,value])=>[name,proof(value)]));
const rows=locale=>[{step:locale+': attachment panel inspect download add remove and restore',pass:true,evidence:{phase:'complete',error:'',source:true,inspected:true,download:true,added:true,removed:true,reloaded:true,priorChanged:true,reopened:true,reopenedDownload:true,reopenNotice:'shell.documentTransfer.file-opened|fixture',artifacts,details:['both PDF readers agree on source','download bytes match original.bin','both PDF readers agree on added','both PDF readers agree on removed','both PDF readers agree on removed','download bytes match added.bin']}},{step:locale+' attachment panel: no console errors beyond known noise',pass:true,evidence:{faults:[],intended:[]}}];
test('ordinary attachment exact receipt and actual exported reopen are mandatory',async()=>{
 const jobs=plan(['--site','candidate','--run','ordinary','--gates','attachments','--site-seal','seal']).jobs;
 assert.deepEqual(jobs.map(x=>x.name),['attachments-en','attachments-de']);
 const cases=JSON.parse(await (await import('node:fs/promises')).readFile(new URL('./ordinary-attachment-gate-cases.json',import.meta.url),'utf8'));
 for(const job of jobs){const value=rows(job.args[0]);assert.equal(valid(value[0].evidence.artifacts),true);assert.equal(validateJobEvidence(job,value).pass,true);
 for(const item of cases){const bad=structuredClone(value);const e=bad[0].evidence;
  if(item.mutation==='missing-reopen')e.reopened=false;
  if(item.mutation==='prior-unchanged')e.priorChanged=false;
  if(item.mutation==='wrong-notice')e.reopenNotice='unrelated';
  if(item.mutation==='missing-reopened-download')e.reopenedDownload=false;
  if(item.mutation==='missing-proof')delete e.artifacts.reloadSave;
  if(item.mutation==='forged-payload')e.artifacts.reopenedDownload.sha256='0'.repeat(64);
  if(item.mutation==='extra-field')e.artifacts.unexpected=proof(Buffer.from('x'));
  assert.equal(validateJobEvidence(job,bad).pass,item.accepted,item.name);
  if(item.schema!==undefined)assert.equal(valid(e.artifacts),item.schema,item.name+' AJV');
 }}
});
test('all eight local artifacts are bound and symlinks are refused',async()=>{
 const root=await mkdtemp(join(fileURLToPath(new URL('./🗑️generated/',import.meta.url)),'ordinary-attachment-'));
 try{for(const locale of ['en','de']){
  const job=plan(['--site','candidate','--run','ordinary','--gates','attachments','--site-seal','seal']).jobs.find(x=>x.args[0]===locale),dir=join(root,job.name),folder=join(dir,'attachments-'+locale);
  await mkdir(folder,{recursive:true});await writeFile(join(dir,'journey.json'),JSON.stringify(rows(locale)));
  const files={source:join(folder,'attachment-source.pdf'),original:join(folder,'original.bin'),added:join(folder,'added.bin'),initialDownload:join(dir,locale+'-original.bin'),addedSave:join(dir,locale+'-attachments-added.pdf'),removedSave:join(dir,locale+'-attachments-removed.pdf'),reloadSave:join(dir,locale+'-attachments-reloaded.pdf'),reopenedDownload:join(dir,locale+'-reopened-added.bin')};
  assert.equal((await readJobEvidence(root,job)).pass,false);
  for(const [key,file] of Object.entries(files))await writeFile(file,bytes[key]);
  assert.equal((await readJobEvidence(root,job)).pass,true);
  for(const [key,file] of Object.entries(files)){await writeFile(file,'tampered');assert.equal((await readJobEvidence(root,job)).pass,false,key);await writeFile(file,bytes[key]);}
  await rm(files.source);await symlink(files.addedSave,files.source);assert.equal((await readJobEvidence(root,job)).pass,false);
 }}finally{await rm(root,{recursive:true,force:true})}
});
