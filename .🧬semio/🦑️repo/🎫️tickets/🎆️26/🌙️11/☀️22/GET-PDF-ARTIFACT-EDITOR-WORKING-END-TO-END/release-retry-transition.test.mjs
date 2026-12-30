import test from 'node:test';
import assert from 'node:assert/strict';
import {DatabaseSync} from 'node:sqlite';
import {readFile,mkdtemp,mkdir,writeFile,rm} from 'node:fs/promises';
import {createRequire} from 'node:module';
import {resolve,join,relative} from 'node:path';
import {fileURLToPath} from 'node:url';
const require=createRequire(import.meta.url),{createRetryTransition,allowed}=require('./release-retry-transition.cjs');
const owner='owner-a',first={release:'rel80',site:'out80',run:'r80'},next={release:'rel81',site:'out81',run:'r81'};
const id='20261228T064136726Z-68361-6pv5y9';
const context={stateDirectory:resolve('state'),generated:resolve('generated')};
const reservation=(names,who=owner)=>({owner:who,names,exclusive:true,lease:'lease-'+names.release});
const create=classifier=>createRetryTransition({owner,context,classifier});
async function building(classifier){
 const c=create(classifier);c.reserve(owner,first,reservation(first));c.preflight(owner,'admitted');c.submit(owner,id);return c;
}
test('one owner, fresh identities, exclusive outputs and normal preflight',()=>{
 const c=create(async()=>({retryable:false}));
 assert.throws(()=>c.reserve('owner-b',first,reservation(first)),/owner/);
 assert.throws(()=>c.reserve(owner,first,{...reservation(first),exclusive:false}),/reservation/);
 assert.throws(()=>c.reserve(owner,{...first,site:first.release},reservation({...first,site:first.release})),/identity/);
 c.reserve(owner,first,reservation(first));assert.throws(()=>c.reserve(owner,next,reservation(next)),/phase/);
 assert.throws(()=>c.submit(owner,id),/phase/);c.preflight(owner,'waiting');assert.equal(c.view().phase,'reserved');
 c.preflight(owner,'admitted');c.submit(owner,id);assert.equal(c.view().phase,'building');
 assert.throws(()=>c.submit(owner,id),/phase/);assert.throws(()=>c.cancel('owner-b'),/owner/);
});
test('only exact classified precompiler failure permits a new unused attempt',async()=>{
 let seen;const c=await building(async args=>(seen=args,{retryable:true,reason:'pre-compiler-memory-refusal',id}));
 await c.buildFailed(owner,id);
 assert.equal(c.view().phase,'retry-ready');assert.equal(seen.release,first.release);assert.equal(seen.site,first.site);
 assert.throws(()=>c.reserve(owner,first,reservation(first)),/used/);
 assert.throws(()=>c.reserve(owner,{...next,site:first.site},reservation({...next,site:first.site})),/used/);
 c.reserve(owner,next,reservation(next));assert.equal(c.view().phase,'reserved');
 c.preflight(owner,'admitted');assert.throws(()=>c.submit(owner,id),/used/);c.submit(owner,'20261228T064136727Z-68362-6pv5y9');
});
test('classifier refusal, wrong run, error, and browser failures are terminal',async()=>{
 for(const classify of [async()=>({retryable:false}),async()=>({retryable:true,reason:'pre-compiler-memory-refusal',id:'other'}),async()=>{throw Error('missing')}]){const c=await building(classify);await c.buildFailed(owner,id);assert.equal(c.view().phase,'stopped');assert.throws(()=>c.reserve(owner,next,reservation(next)),/phase/)}
 const a=await building(async()=>({retryable:true,id,reason:'pre-compiler-memory-refusal'}));await a.buildFailed(owner,'foreign');assert.equal(a.view().phase,'stopped');
 const b=await building(async()=>({retryable:false}));b.sealed(owner,id);b.browser(owner,id,'failed');assert.equal(b.view().phase,'stopped');assert.throws(()=>b.reserve(owner,next,reservation(next)),/phase/);
 const foreign=await building(async()=>({retryable:false}));foreign.sealed(owner,id);foreign.browser(owner,'foreign','passed');assert.equal(foreign.view().phase,'stopped');
 const d=create(async()=>({retryable:false}));d.reserve(owner,first,reservation(first));d.preflight(owner,'refused');assert.equal(d.view().phase,'stopped');
});
test('cancel during pending classification cannot resurrect a retry',async()=>{
 let done;const c=await building(()=>new Promise(resolve=>{done=resolve}));const waiting=c.buildFailed(owner,id);assert.equal(c.view().phase,'classifying');
 c.cancel(owner);done({retryable:true,reason:'pre-compiler-memory-refusal',id});await waiting;assert.equal(c.view().phase,'stopped');
});
test('successful acceptance ends at handoff without installation',async()=>{
 const c=await building(async()=>({retryable:false}));c.sealed(owner,id);c.browser(owner,id,'passed');assert.equal(c.view().phase,'done');
 assert.throws(()=>c.reserve(owner,next,reservation(next)),/phase/);assert.equal(c.install,undefined);
});
test('neutral transition matrix agrees with independent SQLite table',async()=>{
 const rows=JSON.parse(await readFile(new URL('./release-retry-transition-cases.json',import.meta.url),'utf8')),db=new DatabaseSync(':memory:');
 try {db.exec("create table t(state text,event text);insert into t values ('new','reserve'),('retry-ready','reserve'),('reserved','preflight'),('ready','submit'),('building','build-failed'),('building','sealed'),('accepting','browser-ok'),('accepting','browser-failed')");const q=db.prepare('select count(*) n from t where state=? and event=?');
 for(const row of rows){assert.equal(allowed(row.state,row.event),row.allowed,row.name);assert.equal(q.get(row.state,row.event).n===1,row.allowed,row.name)}
 }finally{db.close()}
});

test('default classifier consumes the exact managed candidate provenance',async()=>{
 const ticket=fileURLToPath(new URL('.',import.meta.url)),root=await mkdtemp(join(ticket,'🗑️generated','retry-transition-'));
 try{
  const stateDirectory=join(root,'state'),generated=join(root,'generated'),run=join(stateDirectory,'f','runs',id);
  await mkdir(run,{recursive:true});await mkdir(generated);
  const marker=join(generated,first.release+'-owner-live-pre.json'),log=join(generated,first.release+'-run.log');
  const command='repo tools exec --light node -- '+relative(process.cwd(),join(ticket,'wait-release-memory.cjs')).replaceAll('\\','/')+' '+first.release+' '+first.site+' --poc-lean';
  await writeFile(log,'Run '+id+': managed\n');
  await writeFile(marker,JSON.stringify({schema:'semio.pdf.owner-snapshot/v1',graph:{variant:{}}}));
  await writeFile(join(run,'run.json'),JSON.stringify({version:1,id,command,state:'failed',exitCode:1,finishedAtMs:5,result:['Error: Release step failed: repo (2)']}));
  await writeFile(join(run,'output.log'),'snapshot written: '+marker+'\nSubmitting the exact release through normal host admission with 1792 MiB carried\n[capacity] admitted command: 1 job(s), 512 MB reserved\nCapacity execution failed / Kapazitätsausführung fehlgeschlagen: Work(Custom { kind: Other, error: "command needs at least 1792 MB of free memory, but even if every run of ours ended this machine could give out only 756 MB above its 3276 MB floor (details), and that did not change for 181 s, so waiting longer cannot help. / deutsch" })\nError: Release step failed: repo (2)\n');
  const c=createRetryTransition({owner,context:{stateDirectory,generated}});
  c.reserve(owner,first,reservation(first));c.preflight(owner,'admitted');c.submit(owner,id);await c.buildFailed(owner,id);
  assert.equal(c.view().phase,'retry-ready');
 }finally{await rm(root,{recursive:true,force:true})}
});

test('caller mutation cannot change the active paths or candidate identity',async()=>{
 const roots={...context};let seen;
 const c=createRetryTransition({owner,context:roots,classifier:async args=>(seen=args,{retryable:false})});
 const candidate={...first},claim=reservation(candidate);c.reserve(owner,candidate,claim);
 candidate.release='rel-other';roots.generated=resolve('elsewhere');
 assert.throws(()=>{c.view().attempt.release='rel-mutated'},TypeError);
 c.preflight(owner,'admitted');c.submit(owner,id);await c.buildFailed(owner,id);
 assert.equal(seen.release,first.release);assert.equal(seen.generated,context.generated);
});
