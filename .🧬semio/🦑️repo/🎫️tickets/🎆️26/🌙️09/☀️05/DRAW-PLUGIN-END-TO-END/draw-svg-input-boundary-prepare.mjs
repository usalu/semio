import {readFile,writeFile,mkdir} from 'node:fs/promises';import {dirname,join} from 'node:path';import {fileURLToPath} from 'node:url';
const ticket=dirname(fileURLToPath(import.meta.url)),out=join(ticket,'🗑️generated');await mkdir(out,{recursive:true});
const harness=await readFile(join(ticket,'draw-svg-input-boundary-harness.rs'),'utf8'),method=await readFile(join(ticket,'draw-svg-input-boundary-method.rs'),'utf8');
const anchor='    include!("draw-svg-input-boundary-method.rs");';if(harness.split(anchor).length!==2)throw Error('handoff harness anchor changed');
await writeFile(join(out,'draw-svg-boundary-harness.rs'),harness.replace(anchor,method));
