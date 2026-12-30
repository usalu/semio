import test from 'node:test';
import assert from 'node:assert/strict';
import {DatabaseSync} from 'node:sqlite';
import {mkdtemp,mkdir,writeFile,rm,readFile} from 'node:fs/promises';
import {join,relative} from 'node:path';
import {fileURLToPath} from 'node:url';
import {createRequire} from 'node:module';
const require=createRequire(import.meta.url),{classifyCandidate}=require('./release-admission-retry.cjs');
const parent=fileURLToPath(new URL('.',import.meta.url));
const cases=JSON.parse(await readFile(new URL('./release-admission-retry-cases.json',import.meta.url),'utf8'));
const id='20261228T064136726Z-68361-6pv5y9',name='reltest',site='outtest';
test('identity-bound terminal memory refusals and neutral negative vectors',async()=>{
 const root=await mkdtemp(join(parent,'🗑️generated','retry-law-'));
 try {for(const item of cases){
  const area=join(root,item.change),gen=join(area,'generated'),state=join(area,'state'),run=join(state,'f','runs',id);
  await mkdir(run,{recursive:true});await mkdir(gen);
  const marker=join(gen,name+'-owner-live-pre.json'),log=join(gen,name+'-run.log');
  const command='repo tools exec --light node -- '+relative(process.cwd(),join(parent,'wait-release-memory.cjs')).replaceAll('\\','/')+' '+name+' '+site+' --poc-lean';
  const record={version:1,id,command,state:'failed',exitCode:1,finishedAtMs:5,result:['Error: Release step failed: repo (2)']};
  let output='snapshot written: '+marker+'\nSubmitting the exact release through normal host admission with 1792 MiB carried\n[capacity] admitted command: 1 job(s), 512 MB reserved\nCapacity execution failed / Kapazitätsausführung fehlgeschlagen: Work(Custom { kind: Other, error: "command needs at least 1792 MB of free memory, but even if every run of ours ended this machine could give out only 756 MB above its 3276 MB floor (details), and that did not change for 181 s, so waiting longer cannot help. / deutsch" })\nError: Release step failed: repo (2)\n';
  if(item.change==='cancel')record.exitCode=130;
  if(item.change==='foreign')record.command=record.command.replace(name,'relforeign');
  if(item.change==='running')record.state='running';
  if(item.change==='missing-refusal')output=output.replace('Capacity execution failed','Other execution failed');
  if(item.change==='wrong-cap')output=output.replace('command needs at least 1792','command needs at least 2304');
  if(item.change==='admitted')output+='[capacity] admitted command: 1 job(s), 1792 MB reserved\n';
  if(item.change==='compiler')output+='   Compiling test-crate v1\n';
  if(item.change==='assembly')output+='Release assembly starting\n';
  if(item.change==='compiler-diagnostic')output+='error[E0425]: compiler failed\n';
  if(item.change==='assembly-diagnostic')output+='Error: assembly validation failed\n';
  if(item.change==='other-error')output+='Error: unrelated failure\n';
  if(item.change==='unknown-lifecycle')output+='worker silently started phase\n';
  if(['bootstrap-read','duplicate-bootstrap-read','malformed-bootstrap-read'].includes(item.change))output=output.replace('512 MB reserved\n','512 MB reserved\nRead '+(item.change==='malformed-bootstrap-read'?'x':'26112')+' inputs\n'+(item.change==='duplicate-bootstrap-read'?'Read 26112 inputs\n':''));
  if(item.change==='unbound-bootstrap-read')output=output.replace('[capacity] admitted command:','Read 26112 inputs\n[capacity] admitted command:');
  if(['bootstrap-refused','bootstrap-false-compiler','bootstrap-false-read','parent-without-bootstrap'].includes(item.change))output=output.replace('[capacity] admitted command: 1 job(s), 512 MB reserved\n','');
  if(['bootstrap-refused','bootstrap-false-compiler','bootstrap-false-read','bootstrap-already-admitted'].includes(item.change))output=output.replace('needs at least 1792','needs at least 512').replace('only 756 MB','only 423 MB');
  if(item.change==='bootstrap-false-compiler')output=output.replace('Capacity execution failed','   Checking test-crate v1\nCapacity execution failed');
  if(item.change==='bootstrap-false-read')output=output.replace('Capacity execution failed','Read 26112 inputs\nCapacity execution failed');
  if(item.change==='extra-admission')output+='[capacity] admitted command: 1 job(s), 1024 MB reserved\n';
  if(item.change==='duplicate-refusal')output+=output;
  await writeFile(log,'Run '+(item.change==='wrong-id'?'20261228T064136726Z-68362-6pv5y9':id)+': managed\n');
  if(item.change!=='missing-snapshot')await writeFile(marker,item.change==='invalid-snapshot'?'{}':JSON.stringify({schema:'semio.pdf.owner-snapshot/v1',graph:{variant:{}}}));
  if(item.change!=='missing-run')await writeFile(join(run,'run.json'),JSON.stringify(record));
  if(item.change!=='missing-output')await writeFile(join(run,'output.log'),output);
  for(const [kind,path] of [['capture',join(gen,name+'.json')],['site',join(gen,site)],['proof',join(gen,name+'-coreproof.json')],['seal',join(gen,name+'-site-seal.json')]])if(item.change===kind)await writeFile(path,'x');
  const result=await classifyCandidate({stateDirectory:state,generated:gen,log,release:name,site});
  assert.equal(result.retryable,item.retry,item.name);
  if(item.change==='bootstrap-refused')assert.equal(result.requestedMiB,512,item.name);
 }
 }finally{await rm(root,{recursive:true,force:true})}
});
test('neutral decisions agree with independent SQLite conjunction',()=>{
 const db=new DatabaseSync(':memory:');
 try {const q=db.prepare('select (?=1 and ?=1 and ?=1 and ?=1 and ?=1) as retry');
  for(const item of cases){const c=item.change;const identity=!['foreign','wrong-id','missing-run','running','cancel'].includes(c),provenance=!['missing-output','missing-snapshot','invalid-snapshot'].includes(c),capacity=!['missing-refusal','wrong-cap','duplicate-refusal','bootstrap-already-admitted','parent-without-bootstrap'].includes(c),precompiler=!['admitted','compiler','assembly','compiler-diagnostic','assembly-diagnostic','other-error','unknown-lifecycle','extra-admission','unbound-bootstrap-read','duplicate-bootstrap-read','malformed-bootstrap-read','bootstrap-false-compiler','bootstrap-false-read'].includes(c),empty=!['capture','site','proof','seal'].includes(c);assert.equal(Boolean(q.get(+identity,+provenance,+capacity,+precompiler,+empty).retry),item.retry,item.name)}
 }finally{db.close()}
});
