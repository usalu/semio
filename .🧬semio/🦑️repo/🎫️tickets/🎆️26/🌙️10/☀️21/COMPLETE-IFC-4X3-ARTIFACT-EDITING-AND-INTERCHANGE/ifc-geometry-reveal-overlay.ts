/** 🔎 Reveals newly inspected dimensions without overriding later user intent. */
function replace(source: string, before: string, after: string): string {
  if (source.split(before).length !== 2) throw Error("geometry.reveal-seam: " + before);
  return source.replace(before, after);
}

export function applyGeometryReveal(source: string): string {
  const start = '  const product = BigInt(id);\n  void operate("inspecting", async control => {';
  const next = `  const product = BigInt(id);
  const retainedHistory = source.history, capturedSnapshot = source.snapshot, revision = retainedHistory?.revision;
  const initiallyFocused = document.activeElement === inspectGeometry || document.activeElement === document.body;
  let interrupted = false, completed = false;
  const reveal = { signal: undefined as AbortSignal | undefined };
  const interrupt = () => { interrupted = true; };
  for (const event of ["focusin", "pointerdown", "keydown", "wheel", "touchstart"]) {
    document.addEventListener(event, interrupt, true);
  }
  void operate("inspecting", async control => {
    reveal.signal = control.signal;`;
  source = replace(source, start, next);
  const end = '    reflectBeamSection(extrusion?.section);\n    reflectPlacement(placement);\n  });\n};\n\nconst propertyEntities';
  const replacement = `    reflectBeamSection(extrusion?.section);
    reflectPlacement(placement);
    completed = !!extrusion;
  }).finally(() => {
    for (const event of ["focusin", "pointerdown", "keydown", "wheel", "touchstart"]) {
      document.removeEventListener(event, interrupt, true);
    }
    if (!completed || !initiallyFocused || interrupted || !reveal.signal || reveal.signal.aborted ||
        model !== current || current.source !== source || source.history !== retainedHistory ||
        source.snapshot !== capturedSnapshot || retainedHistory?.revision !== revision ||
        entity.value !== id || extrusionDepth.disabled || extrusionForm.hidden) return;
    const pane = extrusionDepth.closest<HTMLElement>(".inspector");
    if (!pane) return;
    if (pane.scrollHeight > pane.clientHeight + 1) {
      const box = pane.getBoundingClientRect();
      const top = Math.max(0, box.top), bottom = Math.min(innerHeight, box.bottom);
      const form = extrusionForm.getBoundingClientRect();
      const target = form.height <= bottom - top ? form : extrusionDepth.getBoundingClientRect();
      const margin = Math.min(8, Math.max(0, (bottom - top - target.height) / 2));
      if (target.bottom > bottom) pane.scrollTop += target.bottom - bottom + margin;
      else if (target.top < top) pane.scrollTop += target.top - top - margin;
      extrusionDepth.focus({ preventScroll: true });
    } else {
      const target = extrusionForm.getBoundingClientRect().height <= innerHeight ? extrusionForm : extrusionDepth;
      target.scrollIntoView({ block: "nearest", inline: "nearest", behavior: "auto" });
    }
  });
};

const propertyEntities`;
  return replace(source, end, replacement);
}
