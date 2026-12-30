const replace=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("visibility focus anchor");return s.replace(a,()=>b)};
export function source(input:string):string{
 return replace(input,`function changeVisibility(current: Model, requested: ReadonlySet<string>): void {
  void operate("changingVisibility", async control => {
    const visibility = await applyModelVisibility(current.placed, current.productMeshes, requested, control);
    control.signal.throwIfAborted();
    current.visibility = visibility;
    resetMeasurement(!placedPreview(current)?.meshes.length);
    scheduleSectionDraw();
  });
}`,`function changeVisibility(current: Model, requested: ReadonlySet<string>): void {
  const origin = document.activeElement === hideSelection ? hideSelection : document.activeElement === showHidden ? showHidden : undefined;
  const source = current.source, selected = committedEntity;
  let moved = false;
  const noteInteraction = (event: Event) => { if (event.isTrusted && event.target !== origin) moved = true; };
  if (origin) for (const type of ["pointerdown", "keydown", "focusin"]) document.addEventListener(type, noteInteraction, true);
  void operate("changingVisibility", async control => {
    const visibility = await applyModelVisibility(current.placed, current.productMeshes, requested, control);
    control.signal.throwIfAborted();
    current.visibility = visibility;
    resetMeasurement(!placedPreview(current)?.meshes.length);
    scheduleSectionDraw();
  }).finally(() => {
    if (!origin) return;
    for (const type of ["pointerdown", "keydown", "focusin"]) document.removeEventListener(type, noteInteraction, true);
    if (moved || model !== current || current.source !== source || committedEntity !== selected || operation || document.activeElement !== document.body) return;
    const target = origin.isConnected && !origin.disabled && !origin.hidden ? origin : !hideSelection.disabled ? hideSelection : canvas;
    target.focus({preventScroll:true});
  });
}`);
}
