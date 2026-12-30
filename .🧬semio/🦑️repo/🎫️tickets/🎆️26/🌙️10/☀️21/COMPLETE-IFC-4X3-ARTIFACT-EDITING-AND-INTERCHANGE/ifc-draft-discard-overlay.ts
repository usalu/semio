/** 🎛️ Keeps selection confirmation current through the native duplicate blur change. */
import assert from "node:assert/strict";

export function keepCapturedDraftCurrent(source:string):string {
  const anchors=[
    ['const markSelectionDraft = (event: Event) => {const target=event.target;if(!(target instanceof HTMLElement))return;',
      'const markSelectionDraft = (event: Event) => {const target=event.target;if(!(target instanceof HTMLElement)||capturedNavigationChange(event,target))return;'],
    ['diagnosticKeep.onclick=()=>settleSelectionIntent(false);',`function capturedNavigationChange(event:Event,target:HTMLElement):boolean {
  if(event.type!=="change"||!diagnosticDialog.open)return false;
  const intent=earlierIntent??propertyIntent??fieldIntent??ordinaryIntent??diagnosticIntent;
  if(!intent||intent.draftEpoch!==diagnosticDraftEpoch)return false;
  const row=intent.draft.controls.find(control=>control.node===target);
  return !!row&&row.value===row.node.value&&
    row.checked===(row.node instanceof HTMLInputElement&&row.node.checked)&&
    row.bad===(row.node instanceof HTMLInputElement&&row.node.validity.badInput);
}
diagnosticKeep.onclick=()=>settleSelectionIntent(false);`],
  ] as const;
  for(const [before,after] of anchors){
    assert.equal(source.split(before).length,2,before);
    source=source.replace(before,after);
  }
  return source;
}
