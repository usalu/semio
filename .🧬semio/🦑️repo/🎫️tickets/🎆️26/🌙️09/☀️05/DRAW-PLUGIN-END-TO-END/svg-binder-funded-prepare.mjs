import {readFile,writeFile,mkdir} from 'node:fs/promises';import {dirname,join} from 'node:path';import {fileURLToPath} from 'node:url';
const ticket=dirname(fileURLToPath(import.meta.url)),out=join(ticket,'🗑️generated');await mkdir(out,{recursive:true});
let text=await readFile(join(ticket,'svg-binder-funded-retirement-harness.rs'),'utf8');
let carrier=await readFile(join(ticket,'svg-binder-carrier.rs'),'utf8');
carrier=carrier.replace('#[derive(semio_framework_value::RetireOwned)]','').replace('#[retire_owned(always_ready, no_cold)]','');
for(const [token,file] of [['__CARRIER__','svg-binder-carrier.rs'],['__TRANSFER__','svg-binder-carrier-transfer.rs'],['__HANDOFF__','svg-binder-funded-handoff.rs']]){if(!text.includes(token))throw Error('missing '+token);const code=file==='svg-binder-carrier.rs'?carrier:await readFile(join(ticket,file),'utf8');text=text.replace(token,code);}
await writeFile(join(out,'svg-binder-funded-harness.rs'),text);
