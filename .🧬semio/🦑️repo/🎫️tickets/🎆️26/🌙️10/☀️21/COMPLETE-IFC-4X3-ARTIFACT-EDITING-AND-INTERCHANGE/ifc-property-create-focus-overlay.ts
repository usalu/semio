const replace=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("property create focus anchor");return s.replace(a,()=>b)};
export function source(input:string):string{
 let s=replace(input,`  const submitted = captureSubmittedForm(current, propertyCreateForm);
  void operate("applying", async control => {`,`  const submitted = captureSubmittedForm(current, propertyCreateForm);
  const active = document.activeElement, origin = active instanceof HTMLElement && propertyCreateForm.contains(active) ? active : undefined;
  const selectedId = committedEntity;
  let moved = false, approvedSource: Model["source"] = source;
  const noteInteraction = (event: Event) => { if (event.isTrusted && event.target !== origin) moved = true; };
  if (origin) for (const type of ["pointerdown", "keydown", "focusin"]) document.addEventListener(type, noteInteraction, true);
  void operate("applying", async control => {`);
 s=replace(s,`    showEdit(current, history, edit);
    if (edit && submitted.fresh()) {
      submitted.consume(edit);
      propertyCreateName.value = "";
      propertyCreateValue.value = "";
      propertyCreateValueLocale = undefined;
      propertyCreateText.value = "";
    }
  });
};

inspectGeometry.onclick`, `    showEdit(current, history, edit);
    approvedSource = current.source;
    if (edit && submitted.fresh()) {
      submitted.consume(edit);
      propertyCreateName.value = "";
      propertyCreateValue.value = "";
      propertyCreateValueLocale = undefined;
      propertyCreateText.value = "";
    }
  }).finally(() => {
    if (!origin) return;
    for (const type of ["pointerdown", "keydown", "focusin"]) document.removeEventListener(type, noteInteraction, true);
    if (moved || model !== current || current.source !== approvedSource || committedEntity !== selectedId || operation || document.activeElement !== document.body || !origin.isConnected || (origin instanceof HTMLInputElement || origin instanceof HTMLButtonElement || origin instanceof HTMLSelectElement || origin instanceof HTMLTextAreaElement) && origin.disabled) return;
    origin.focus({preventScroll:true});
  });
};

inspectGeometry.onclick`);
 return s;
}
