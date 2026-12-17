import assert from 'node:assert/strict';
import {readFile,writeFile} from 'node:fs/promises';
for(const name of ['./stage-angle-grinder-revoke.mjs','./stage-angle-grinder-live-archive-test.mjs']) {const {plannedEdits}=await import(name);for(const[p,b] of plannedEdits){const current=await readFile(p);assert(current.equals(Buffer.from(b)),p+' changed since staging');}for(const[p,b,a] of plannedEdits){const current=await readFile(p);assert(current.equals(Buffer.from(b)),p+' changed before write');await writeFile(p,a);console.log('updated '+p);}}
