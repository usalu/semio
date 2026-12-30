const replace=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("property edit focus anchor");return s.replace(a,()=>b)};
export function source(input:string):string{
 let s=replace(input,`  if (!current || source?.edition !== "IFC4X3_ADD2" || !property || property.shared || property.formula !== undefined || !locale) return;
  if (property.kind === "unset") {`,`  if (!current || source?.edition !== "IFC4X3_ADD2" || !property || property.shared || property.formula !== undefined || !locale) return;
  const submit = (task: (control: OperationControl) => Promise<void>) => {
    const active = document.activeElement, origin = active instanceof HTMLElement && propertyForm.contains(active) ? active : undefined;
    const selected = committedEntity, row = property.id;
    let moved = false, approvedSource: Model["source"] = source;
    const noteInteraction = (event: Event) => { if (event.isTrusted && event.target !== origin) moved = true; };
    if (origin) for (const type of ["pointerdown", "keydown", "focusin"]) document.addEventListener(type, noteInteraction, true);
    void operate("applying", async control => { await task(control); approvedSource = current.source; }).finally(() => {
      if (!origin) return;
      for (const type of ["pointerdown", "keydown", "focusin"]) document.removeEventListener(type, noteInteraction, true);
      if (moved || model !== current || current.source !== approvedSource || committedEntity !== selected || selectedProperty()?.id !== row || operation || document.activeElement !== document.body || propertyForm.hidden || !origin.isConnected || (origin instanceof HTMLInputElement || origin instanceof HTMLButtonElement || origin instanceof HTMLSelectElement || origin instanceof HTMLTextAreaElement) && origin.disabled) return;
      origin.focus({preventScroll:true});
    });
  };
  if (property.kind === "unset") {`);
 s=replace(s,`    void operate("applying", async control => {
      const scalar = editPropertyScalar({kind, type}, input, language);`,`    submit(async control => {
      const scalar = editPropertyScalar({kind, type}, input, language);`);
 s=replace(s,`  void operate("applying", async control => {
    const scalar = editPropertyScalar(property, input, language);`,`  submit(async control => {
    const scalar = editPropertyScalar(property, input, language);`);
 return s;
}
