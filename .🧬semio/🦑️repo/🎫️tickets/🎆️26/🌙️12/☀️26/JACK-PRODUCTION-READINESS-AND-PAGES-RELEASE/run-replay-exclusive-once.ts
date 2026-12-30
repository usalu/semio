import {open,readFile,lstat} from 'node:fs/promises';
import {spawn} from 'node:child_process';
import {createHash} from 'node:crypto';
import {resolve} from 'node:path';
import {PRODUCER, TICKET, validTerminal, validRunning, validRunningIdentity, successfulTerminal} from './replay-producer-guard.ts';
import {readProcessStartV1} from '../../../../../../../🧰️framework/🔨️modules/🏃️process/🔖️identity/🟦️.ts';
import {stageOverlayLockV1} from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🧹️retention/🟦️.ts';
import {readPatchStageV1} from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🩹️patch/🟦️.ts';
import {readLandPolicyV1} from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts';
const root=process.cwd();
const ticket=TICKET;
const stage=ticket+'/🗑️generated/pq';
const producer=PRODUCER;
const digest='48915f76229e64c32ae2df4e3bab8b1308a5d64cfa6e36fefd982f5c2be1e750';
const manifest='✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack/Cargo.toml';
const names=['original_projection_matches_the_existing_binary_mirror','projection_borrows_the_exact_owner_and_observes_changed_values_and_variants','tagged_pack_cursor_matches_the_real_jack_codec_across_chunk_sizes','pack_cursor_rejects_an_equal_but_different_original_owner','denied_selection_never_visits_the_original_and_a_different_owner_is_refused','reply_close_denial_and_unselected_reentry_preserve_the_real_binding','exclusive_jack_original_outlives_source_and_retires_through_real_binding'];
const args=['stage','cargo',stage,'--store=shared','--configuration=prototype','--language','en','--','test','--offline','--manifest-path',manifest,'-p','semio-s-artifact-trinity-jack-language-service','--lib','operation_codec','--','--test-threads=1'];
const mode=process.argv[2];
if(process.argv.length!==3||!['--execute','--after-flow'].includes(mode)) { console.log('UNARMED: no build was started; explicit --execute or --after-flow is required.'); process.exit(0); }
const producerPath=resolve(root,'.cache/f/runs',producer,'run.json');
async function record(){
 const info=await lstat(producerPath);if(!info.isFile()||info.isSymbolicLink())throw Error('producer record is not a regular file');
 return JSON.parse(await readFile(producerPath,'utf8'));
}
async function terminal(){
 const row=await record();
 if(!validTerminal(row))throw Error('Flow producer is not terminal or its receipt changed');
 return row;
}
if(mode==='--after-flow'){
 const release=stageOverlayLockV1(resolve(root,ticket,'🗑️generated/pq-flow-wait'));
 try {
  const deadline=Date.now()+2*60*60*1000;
  for(let turn=0;;turn++){
   const row=await record();
   if(successfulTerminal(row))break;
   if(validTerminal(row))throw Error('Flow producer failed; native exercise was not started');
   if(!validRunning(row))throw Error('Flow producer receipt changed or is invalid');
   const observed=readProcessStartV1(37121);
   if(!validRunningIdentity(row,observed)){
    const latest=await record();
    if(successfulTerminal(latest))break;
    if(validTerminal(latest))throw Error('Flow producer failed; native exercise was not started');
    throw Error('Flow producer PID is gone, reused or not verifiable');
   }
   if(Date.now()>=deadline)throw Error('Flow producer wait expired');
   if(turn%4===0)console.log('Waiting for the exact Flow producer; native exercise has not started.');
   await new Promise(resolve=>setTimeout(resolve,15000));
  }
 } finally {release();}
}
const first=await terminal();
if(mode==='--after-flow'&&!successfulTerminal(first))throw Error('Flow producer did not finish successfully');
const checked=readPatchStageV1(root,resolve(root,stage),readLandPolicyV1());
if(checked.digest!==digest)throw Error('stage descriptor changed');
checked.verify();
const patch=await readFile(resolve(root,stage,'candidate.patch'));
const stageDoc=JSON.parse(await readFile(resolve(root,stage,'patch-stage.json'),'utf8'));
if(createHash('sha256').update(patch).digest('hex')!==stageDoc.patchSha256)throw Error('patch changed');
const claim=await open(resolve(root,ticket,'🗑️generated/pq-native-once.claim'),'wx');
await claim.writeFile(JSON.stringify({version:1,producer,producerExit:first.exitCode,descriptor:digest,at:new Date().toISOString()})+'\n');await claim.close();
const last=await terminal();if(last.finishedAtMs!==first.finishedAtMs||last.exitCode!==first.exitCode||mode==='--after-flow'&&!successfulTerminal(last))throw Error('producer receipt changed before dispatch');
const log=await open(resolve(root,ticket,'🗑️generated/pq-native-once.log'),'wx');
const childEnvironment={...process.env};
delete childEnvironment.SEMIO_RUN_ID;
delete childEnvironment.SEMIO_RUN_DIRECTORY;
const child=spawn('repo',args,{cwd:root,env:childEnvironment,stdio:['ignore','pipe','pipe']});
let output='',overflow=false;let writes=Promise.resolve();
const consume=(data:Buffer)=>{const text=data.toString('utf8');process.stdout.write(text);writes=writes.then(async()=>{await log.write(data);});if(output.length+text.length>4_000_000)overflow=true;else output+=text;};
child.stdout.on('data',consume);child.stderr.on('data',consume);
const code=await new Promise<number|null>((done,fail)=>{child.once('error',fail);child.once('close',done);});
await writes;await log.close();
if(code!==0||overflow||!names.every(name=>output.split('\n').some(line=>line.includes('::'+name+' ... ok')))||!/test result: ok\. 7 passed; 0 failed;/u.test(output))throw Error('managed native exercise did not prove all seven named tests');
console.log('NATIVE LAWS PASSED: seven named laws; replay capability remains disabled.');
