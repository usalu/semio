type SectionFocus = { model: Model; view: Preview; id: string; plane: SectionPlane; controller: AbortController; pending: boolean; cancelled: boolean; work: number; bounds?: MeshBounds };
let sectionFocus: SectionFocus | undefined;
const sectionFocusControl = document.createElement("button");
sectionFocusControl.type = "button";
sectionFocusControl.id = "section-focus-control";
sectionFocusControl.hidden = true;
focusSelection.insertAdjacentElement("afterend", sectionFocusControl);
sectionFocusControl.onclick = () => {
 const entry = sectionFocus;
 if (!entry) return;
 if (entry.pending) { entry.controller.abort(); entry.pending = false; entry.cancelled = true; updateControls(); }
 else if (entry.cancelled) { cancelSectionFocus(); updateControls(); }
};
function cancelSectionFocus(): void {
 const previous = sectionFocus;
 sectionFocus = undefined;
 previous?.controller.abort();
}
function updateSectionFocusLabel(): void {
 const pending = sectionFocus?.pending === true;
 focusSelection.setAttribute("aria-busy", String(pending));
 sectionFocusControl.hidden = !pending && !sectionFocus?.cancelled;
 if (locale) sectionFocusControl.textContent = pending ? (locale === "de" ? "Berechnung abbrechen" : "Cancel calculation") : (locale === "de" ? "Berechnung wiederholen" : "Retry calculation");
 if (locale) focusSelection.textContent = labels[locale].focusSelection + (pending ? " · " + sectionFocus!.work : "");
}
function sameFocusPlane(a: SectionPlane | undefined, b: SectionPlane): boolean {
 return !!a && a.axis === b.axis && a.side === b.side && a.offset === b.offset;
}
function selectionBounds(current: Model, id: string): MeshBounds | undefined {
 const view = placedPreview(current);
 if (current.typePreview || current.visibility?.hidden.has(id) || !view) { cancelSectionFocus(); return; }
 const bounds = view.productBounds.get(id);
 const plane = activeSection(current);
 if (!bounds || !plane) { cancelSectionFocus(); return bounds; }
 if (!Number.isFinite(plane.offset)) { cancelSectionFocus(); return; }
 let entry = sectionFocus;
 if (!entry || entry.model !== current || entry.view !== view || entry.id !== id || !sameFocusPlane(plane, entry.plane)) {
  cancelSectionFocus();
  const job: SectionFocus = { model: current, view, id, plane: {...plane}, controller: new AbortController(), pending: true, cancelled: false, work: 0 };
  sectionFocus = job;
  const finish = (result?: MeshBounds) => {
   if (sectionFocus !== job) return;
   if (model !== current || placedPreview(current) !== view || current.typePreview || current.visibility?.hidden.has(id) || entity.value !== id || !sameFocusPlane(activeSection(current), job.plane)) {
    cancelSectionFocus(); updateControls(); return;
   }
   if (job.cancelled) return;
   job.pending = false;
   job.bounds = result;
   const focused = document.activeElement === sectionFocusControl;
   updateControls();
   if (focused) (result ? focusSelection : canvas).focus();
  };
  void sectionSelectionBounds(view.meshes, id, job.plane, () => hostContinuations.yieldContinuation(), job.controller.signal, work => {
   if (sectionFocus === job) { job.work = work; updateSectionFocusLabel(); }
  }).then(finish, () => finish());
  entry = job;
 }
 return entry.pending ? undefined : entry.bounds;
}
