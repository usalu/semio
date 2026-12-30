import {test} from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdtemp,mkdir,rm,writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import {validPngProgress,pngProgressOutcome,publishPngProgress,verifyPngTimingInconclusive} from './png-progress-evidence.mjs';

const sha='a'.repeat(64);
function run(locale,fast=false){
 const filename=locale==='en'?'pages.zip':'seiten.zip';
 return [{step:locale+': PNG progress and cancel',pass:!fast,evidence:{
   phase:fast?'completed-before-cancel':'complete',error:'',settleMs:3000,
   fixture:{sha256:sha,pages:2,readers:['pypdf','pymupdf'],blue:[0,0,255]},
   success:{sha256:sha,pages:2,width:1275,height:1650,pixels:[[0,0,255],[0,255,0]],names:['page-1.png','page-2.png']},
   filename,downloads:fast?[filename]:[],
   ...(fast?{observation:'progress'}:{taskId:'job:a#1',progress:locale==='en'?'Rendering page 1 of 2 · 2 s':'Seite 1 von 2 wird gerendert · 2 s',cancelClicked:true,screenshotSha256:sha})
 }},{step:locale+' PNG progress: no console errors beyond known noise',pass:true,evidence:{faults:[],intended:[]}}];
}
test('verified early translated ZIP only makes the timing proof inconclusive',()=>{
 const rows=[...run('en'),...run('de',true)];
 assert.equal(pngProgressOutcome([...run('en'),...run('de')]),'passed');
 assert.equal(pngProgressOutcome(rows),'inconclusive');
 assert.equal(validPngProgress(rows),false);
 const controls=[
  r=>r[2].evidence.cancelClicked=true,
  r=>r[2].evidence.error='page crashed',
  r=>r[2].evidence.downloads.push('seiten.zip'),
  r=>r[2].evidence.screenshotSha256=sha,
  r=>r[2].evidence.success.pixels.reverse(),
  r=>r[2].evidence.observation='cancel',
  r=>r[2].evidence.filename='pages.zip',
  r=>r[3].evidence.faults.push('console fault'),
  r=>r.push({step:'driver failed',pass:false})
 ];
 for(const change of controls){const copy=structuredClone(rows);change(copy);assert.equal(pngProgressOutcome(copy),'failed');}
});

test('only physically intact evidence under the same candidate can confirm inconclusive timing',async()=>{
 const output=await mkdtemp(fileURLToPath(new URL('./🗑️generated/png-timing-',import.meta.url)));
 try {
  const site='/physical/candidate',identity={sha256:'b'.repeat(64),captureSha256:'c'.repeat(64)};
  const original=Buffer.from('fixture'),bundle=Buffer.from('archive'),screenshot=Buffer.from('screenshot');
  const hash=value=>createHash('sha256').update(value).digest('hex');
  const path=join(output,'browser');await mkdir(path);
  const rows=[...run('en'),...run('de',true)];
  for(const [i,lang] of ['en','de'].entries()){
   const evidence=rows[i*2].evidence;
   evidence.fixture.sha256=hash(original);evidence.success.sha256=hash(bundle);
   await writeFile(join(path,lang+'-png-progress.pdf'),original);
   await writeFile(join(path,lang+'-png-progress.zip'),bundle);
   if(i===0){evidence.screenshotSha256=hash(screenshot);await writeFile(join(path,lang+'-png-progress.png'),screenshot);}
  }
  await writeFile(join(path,'journey.json'),JSON.stringify(rows));
  const result=await publishPngProgress({output,site,code:1,expected:identity,verify:async()=>identity});
  assert.equal(result.outcome,'inconclusive');
  assert.equal(result.pass,false);
  assert.deepEqual(await verifyPngTimingInconclusive(output,site,identity),result.evidence);
  await assert.rejects(verifyPngTimingInconclusive(output,site,{...identity,sha256:'d'.repeat(64)}),/did not reconcile/);
  await assert.rejects(verifyPngTimingInconclusive(output,site+'-other',identity),/did not reconcile/);
  await writeFile(join(path,'de-png-progress.zip'),original);
  await assert.rejects(verifyPngTimingInconclusive(output,site,identity),/artifact mismatch/);
 }finally{await rm(output,{recursive:true,force:true});}
});
