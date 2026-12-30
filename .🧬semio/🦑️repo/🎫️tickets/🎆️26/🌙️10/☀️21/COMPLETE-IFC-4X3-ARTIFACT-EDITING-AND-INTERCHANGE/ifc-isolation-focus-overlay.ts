const replace=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("isolation focus anchor");return s.replace(a,()=>b)};
export function source(input:string):string{
 return replace(input,`  void operate("isolating", async control => {
    const visible = placedPreview(current)!;
    const isolated = await deriveIsolationPreview(current,visible,current.productMeshes,id,control);
    control.signal.throwIfAborted();
    const placedSection = { enabled: sectionEnabled.checked, axis: sectionAxis.value, side: sectionSide.value, offset: sectionOffset.value };
    current.isolation = { id, camera: { ...camera }, view: isolated, placedSection };
    setSectionRange();
    resetMeasurement();
    viewport.fit();
  });`,`  const restoreFocus = document.activeElement === isolate, source = current.source;
  let moved = false;
  const noteInteraction = (event: Event) => { if (event.isTrusted && event.target !== isolate) moved = true; };
  if (restoreFocus) for (const type of ["pointerdown", "keydown", "focusin"]) document.addEventListener(type, noteInteraction, true);
  void operate("isolating", async control => {
    const visible = placedPreview(current)!;
    const isolated = await deriveIsolationPreview(current,visible,current.productMeshes,id,control);
    control.signal.throwIfAborted();
    const placedSection = { enabled: sectionEnabled.checked, axis: sectionAxis.value, side: sectionSide.value, offset: sectionOffset.value };
    current.isolation = { id, camera: { ...camera }, view: isolated, placedSection };
    setSectionRange();
    resetMeasurement();
    viewport.fit();
  }).finally(() => {
    if (!restoreFocus) return;
    for (const type of ["pointerdown", "keydown", "focusin"]) document.removeEventListener(type, noteInteraction, true);
    if (moved || model !== current || current.source !== source || committedEntity !== id || operation || document.activeElement !== document.body) return;
    (isolate.isConnected && !isolate.disabled && !isolate.hidden ? isolate : canvas).focus({preventScroll:true});
  });`);
}
