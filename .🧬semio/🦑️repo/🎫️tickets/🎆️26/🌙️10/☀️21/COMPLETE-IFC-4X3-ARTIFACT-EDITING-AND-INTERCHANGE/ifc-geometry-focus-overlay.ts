const replace=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("geometry focus anchor");return s.replace(a,()=>b)};
export function source(input:string):string{
 let s=replace(input,`  if (current.entities.get(entity.value)?.typeName === "IFCSLAB" && !target.section) return;
  void operate("applying", async control => {`,`  if (current.entities.get(entity.value)?.typeName === "IFCSLAB" && !target.section) return;
  const active = document.activeElement, origin = active instanceof HTMLElement && extrusionForm.contains(active) ? active : undefined;
  const selected = committedEntity;
  let moved = false, approvedSource: Model["source"] = source;
  const noteInteraction = (event: Event) => { if (event.isTrusted && event.target !== origin) moved = true; };
  if (origin) for (const type of ["pointerdown", "keydown", "focusin"]) document.addEventListener(type, noteInteraction, true);
  void operate("applying", async control => {`);
 s=replace(s,`    normalizeRoundDraft?.();
  });
};

placementForm.onsubmit`, `    approvedSource = current.source;
    normalizeRoundDraft?.();
  }).finally(() => {
    if (!origin) return;
    for (const type of ["pointerdown", "keydown", "focusin"]) document.removeEventListener(type, noteInteraction, true);
    if (moved || model !== current || current.source !== approvedSource || committedEntity !== selected || operation || document.activeElement !== document.body || extrusionForm.hidden || !origin.isConnected || (origin instanceof HTMLInputElement || origin instanceof HTMLButtonElement) && origin.disabled) return;
    origin.focus({preventScroll:true});
  });
};

placementForm.onsubmit`);
 return s;
}
