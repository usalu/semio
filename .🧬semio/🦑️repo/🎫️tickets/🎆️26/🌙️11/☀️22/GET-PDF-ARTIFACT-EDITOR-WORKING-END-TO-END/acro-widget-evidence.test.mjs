import {test} from 'node:test';
import assert from 'node:assert/strict';
import {validateJobEvidence} from './acceptance-evidence.mjs';

for (const locale of ['en','de']) test('forms evidence '+locale, () => {
  const job = {name:'forms-'+locale,script:'acro-widget-journey.ts',args:[locale],env:{}};
  const proof = state => ({ok:true,output:'pymupdf+pypdf Grace '+state+' checkbox states render distinctly\n'});
  const rows = [
    {step:locale+': canvas widget to Object field, undo and redo',pass:true,evidence:{initial:'Ada',undo:'Ada',redo:'Grace'}},
    {step:locale+': saved text and non-Yes checkbox verified',pass:true,evidence:proof('Off')},
    {step:locale+': checkbox restores non-Yes on-state',pass:true,evidence:proof('Approved')},
    {step:locale+': reopen preserves edited form',pass:true,evidence:{reopenedText:'Grace',proof:proof('Approved'),notice:'file-opened'}}
  ];
  assert.equal(validateJobEvidence(job,rows).pass,true);
  assert.equal(validateJobEvidence(job,[{step:'anything',pass:true}]).pass,false);
  assert.equal(validateJobEvidence(job,rows.slice(0,3)).pass,false);
  assert.equal(validateJobEvidence({...job,name:'forms-other'},rows).pass,false);
  for(const index of [1,2,3]) {
    const bad=structuredClone(rows);const target=index===3?bad[index].evidence.proof:bad[index].evidence;
    target.output='pymupdf+pypdf Grace Approved appearance states';
    assert.equal(validateJobEvidence(job,bad).pass,false);
  }
  const bad=structuredClone(rows);bad[3].evidence.notice='';assert.equal(validateJobEvidence(job,bad).pass,false);
});
