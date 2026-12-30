const replace=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("opening no-op anchor");return s.replace(a,()=>b)};
export function source(input:string):string{
 let s=replace(input,`const markSelectionDraft = (event: Event) => {const target=event.target;if(!(target instanceof HTMLElement)||capturedNavigationChange(event,target))return;`,`const equivalentFormChanges = new WeakMap<HTMLFormElement, { version: number; rows: readonly { node: HTMLInputElement | HTMLTextAreaElement | HTMLSelectElement; value: string; checked: boolean; bad: boolean }[] }>();
function capturedEquivalentChange(event: Event, target: HTMLElement): boolean {
 if (event.type !== "change") return false;
 const form = target.closest("form"), captured = form && equivalentFormChanges.get(form);
 if (!form || !captured || (formDraftVersions.get(form) ?? 0) !== captured.version) return false;
 const row = captured.rows.find(row => row.node === target);
 return !!row && row.value === row.node.value && row.checked === (row.node instanceof HTMLInputElement && row.node.checked) && row.bad === (row.node instanceof HTMLInputElement && row.node.validity.badInput);
}
const markSelectionDraft = (event: Event) => {const target=event.target;if(!(target instanceof HTMLElement)||capturedNavigationChange(event,target)||capturedEquivalentChange(event,target))return;`);
 s=replace(s,` return {fresh,consume};`,`  const consumeEquivalent=()=>{if(!fresh())return;equivalentFormChanges.set(form,{version,rows});if(dirtySelectionForms.delete(form)){diagnosticDraftEpoch++;reconcileUnloadProtection();}};
  return {fresh,consume,consumeEquivalent};`);
 s=replace(s,`  if (target && input.position.x === target.position.x && input.position.y === target.position.y && input.position.z === target.position.z &&
    input.length === target.length && input.thickness === target.thickness && input.height === target.height) return;
  const submitted = captureSubmittedForm(current, openingForm);`,`  const submitted = captureSubmittedForm(current, openingForm);
  if (target && input.position.x === target.position.x && input.position.y === target.position.y && input.position.z === target.position.z &&
    input.length === target.length && input.thickness === target.thickness && input.height === target.height) { submitted.consumeEquivalent(); return; }`);
 return s;
}
