import { readFileSync } from 'node:fs';
import { strict as assert } from 'node:assert';
import { createHeldAdmission } from './held-admission-candidate.mjs';
const cases=JSON.parse(readFileSync(new URL('./held-admission-vectors.json',import.meta.url))).cases;
for(const c of cases){
 const api=createHeldAdmission(), hold=api.reserve('pdf','insert-image','import','file'),entry={controllerId:'pdf',action:'insert-image',provenance:{inputSeq:4}},other={...entry};assert.equal(api.bind(hold.lifecycle,entry),'bound');
 const anchored={scope:'owner'};assert.equal(api.authorize(entry,anchored),true);
 let reservation=c.reservation==='none'?undefined:c.reservation==='fake'?{}:api.reservationForEntry(c.reservation==='other-entry'?other:entry);
 anchored.reservation=reservation;
 if(c.state==='retired')hold.retire();if(c.state==='taken')assert.equal(api.claim(anchored,'pdf','import',()=>true).kind,'held');
 const effectOwner=c.ownerMatch?anchored:{...anchored};
 const result=api.claim(effectOwner,c.controller?'pdf':'foreign',c.route?'import':'other',()=>c.current);assert.equal(result.kind,c.expected,c.name);
}
const api=createHeldAdmission(),hold=api.reserve('pdf','insert-image','import','file'),entry={controllerId:'pdf',action:'insert-image'};hold.retire();assert.equal(api.bind(hold.lifecycle,entry),'rejected');assert.equal(api.bind({},entry),'ordinary');
console.log(cases.length+' held-admission neutral vectors passed');
