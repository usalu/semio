import {readFile,writeFile,mkdir} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {dirname,join} from 'node:path';
import {fileURLToPath} from 'node:url';
const root=dirname(fileURLToPath(import.meta.url)), generated=join(root,'🗑️generated'), c5=join(generated,'c5'), c6=join(generated,'c6');
const receipt=JSON.parse(await readFile(join(generated,'cancellation-c5-receipt.json'),'utf8'));
const meta=JSON.parse(await readFile(join(c6,'stage.json'),'utf8'));
const hash=b=>createHash('sha256').update(b).digest('hex');
const owner=Object.keys(receipt.live).find(p=>p.includes('full-operation'));
for(const [p,h] of Object.entries(receipt.live)){const live=await readFile(p);if(hash(live)!==meta.bases[p])throw Error('live base changed: '+p);if(p!==owner&&hash(live)!==h)throw Error('unexpected base change: '+p);}
for(const [p,h] of Object.entries(receipt.files))if(hash(await readFile(join(c5,p)))!==h)throw Error('c5 changed: '+p);
const before='let pumped = cx.with_retained_loan(producer,|loaned|loaned.with_original_work_loan(step_fuel,step_deadline_us,|same|session.pump_one_for_interactive_turn(same)));';
const after='let lease=self.cancellation_lease.as_ref().map(|lease|lease.cancel_token());\n        let pumped = cx.with_retained_loan(producer,|loaned|loaned.with_original_work_loan(step_fuel,step_deadline_us,|same|match lease{Some(token)=>same.with_scoped_cancel_observation(token,|same|session.pump_one_for_interactive_turn(same)),None=>session.pump_one_for_interactive_turn(same)}));';
const old=await readFile(join(c5,'base',receipt.live[owner]),'utf8'), oldCandidate=await readFile(join(c5,'tree',owner),'utf8'), current=await readFile(owner,'utf8');
if(old.split(before).length!==2||old.replace(before,after)!==oldCandidate||current.split(before).length!==2)throw Error('owner hunk mismatch');
const results={};
for(const [p,h] of Object.entries(receipt.files)){if(!p.startsWith('tree/'))continue;const destination=join(c6,p);if(destination.length>256)throw Error('path too long');const data=p==='tree/'+owner?Buffer.from(current.replace(before,after)):await readFile(join(c5,p));await mkdir(dirname(destination),{recursive:true});await writeFile(destination,data);results[p]=hash(data);}
await writeFile(join(generated,'cancellation-c6-receipt.json'),JSON.stringify({stage:'c6',live:meta.bases,files:results},null,2)+'\n',{flag:'wx'});
console.log(JSON.stringify({stage:'c6',files:Object.keys(results).length,owner:results['tree/'+owner]}));
