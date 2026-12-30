export function source(input: string): string {
  const replace = (before: string, after: string) => {
    if (input.split(before).length !== 2) throw Error("opening draft guard anchor");
    input = input.replace(before, () => after);
  };
  replace(`historyDraftLimit: "Input is too large to safely undo or redo;`, `openingDraftLimit: "Input is too large to safely create the opening; shorten or apply it first.", openingDraftStale: "The opening request is no longer current.", historyDraftLimit: "Input is too large to safely undo or redo;`);
  replace(`historyDraftLimit: "Die Eingabe ist für Rückgängig oder Wiederholen zu groß;`, `openingDraftLimit: "Die Eingabe ist für das Erstellen der Öffnung zu groß; kürzen oder übernehmen Sie sie zuerst.", openingDraftStale: "Die Öffnungsanforderung ist nicht mehr aktuell.", historyDraftLimit: "Die Eingabe ist für Rückgängig oder Wiederholen zu groß;`);
  replace(`let historyIntent: HistoryIntent | undefined;`, `let historyIntent: HistoryIntent | undefined;
type OpeningDraftIntent = { owner: Model; source: Model["source"]; view: Preview | undefined; edit: object; selected: string; generation: number; draftEpoch: number; textEpoch: number; draft: DiagnosticDraftSnapshot; documentText: string; language: typeof locale; origin: HTMLButtonElement };
let openingDraftIntent: OpeningDraftIntent | undefined, resumingOpening = false;`);
  replace(`  const intent=historyIntent??earlierIntent??propertyIntent??fieldIntent??ordinaryIntent??diagnosticIntent;\n  if(!intent||intent.draftEpoch`, `  const intent=openingDraftIntent??historyIntent??earlierIntent??propertyIntent??fieldIntent??ordinaryIntent??diagnosticIntent;\n  if(!intent||intent.draftEpoch`);
  replace(`const intent=historyIntent??earlierIntent??propertyIntent??fieldIntent??ordinaryIntent??diagnosticIntent;historyIntent=undefined;`, `const intent=openingDraftIntent??historyIntent??earlierIntent??propertyIntent??fieldIntent??ordinaryIntent??diagnosticIntent;openingDraftIntent=undefined;historyIntent=undefined;`);
  replace(`function settleSelectionIntent(accept:boolean):void {if(historyIntent)`, `function settleSelectionIntent(accept:boolean):void {if(openingDraftIntent){settleOpeningDraft(accept);return;}if(historyIntent)`);
  replace(`openingForm.onsubmit = event => {`, `function openingOtherDraftsPending(current: Model): boolean {
  const property = selectedProperty();
  if (property && propertyDraftChanged(property)) return true;
  const extrusion = current.extrusionByProduct.get(entity.value);
  if (extrusion && !extrusionForm.hidden && (numericGeometryDraftChanged(extrusionDepth, extrusion.value) || !!extrusion.section && (numericGeometryDraftChanged(beamSectionWidth, extrusion.section.width.value) || numericGeometryDraftChanged(beamSectionHeight, extrusion.section.height.value)) || !!extrusion.roundColumn && numericGeometryDraftChanged(roundRadius, extrusion.roundColumn.radius.value))) return true;
  const placement = current.placementByProduct.get(entity.value);
  return !!placement && !placementForm.hidden && placementInput.some((input, index) => numericGeometryDraftChanged(input, placement.coordinates[index])) || !rotationForm.hidden && (rotationDegrees.validity.badInput || rotationDegrees.value !== "");
}
function settleOpeningDraft(accept: boolean): void {
  const intent = openingDraftIntent;
  openingDraftIntent = undefined;
  if (diagnosticDialog.open) diagnosticDialog.close();
  if (!intent) return;
  const draft = captureDiagnosticDraft();
  const fresh = intent.origin.isConnected && !intent.origin.disabled && model === intent.owner && intent.owner.source === intent.source && editIdentity === intent.edit && committedEntity === intent.selected && entity.value === intent.selected && openingOwner === intent.selected && openingMode !== "edit" && !openingFields.disabled && (intent.owner.typePreview?.view ?? placedPreview(intent.owner)) === intent.view && pickGeneration === intent.generation && diagnosticDraftEpoch === intent.draftEpoch && textDraftEpoch === intent.textEpoch && documentName.value === intent.documentText && locale === intent.language && !!draft && sameDiagnosticDraft(intent.draft, draft) && !operation && !replaceModel.open && !draftChooser.open && !recoveryPanel.isOpen();
  if (accept && fresh) {
    resumingOpening = true;
    try { openingForm.requestSubmit(intent.origin); } finally { resumingOpening = false; }
  } else {
    if (accept && !fresh) setStatus("openingDraftStale");
    if (intent.origin.isConnected) intent.origin.focus();
  }
}
function requestOpeningDraft(owner: Model): void {
  if (!locale || diagnosticDialog.open) return;
  const draft = captureDiagnosticDraft(), documentText = documentName.value, origin = element<HTMLButtonElement>("opening-apply");
  if (!draft || documentText.length > diagnosticDraftLimit) { setStatus("openingDraftLimit"); return; }
  openingDraftIntent = { owner, source: owner.source, view: owner.typePreview?.view ?? placedPreview(owner), edit: editIdentity, selected: committedEntity, generation: pickGeneration, draftEpoch: diagnosticDraftEpoch, textEpoch: textDraftEpoch, draft, documentText, language: locale, origin };
  diagnosticMessage.textContent = locale === "de" ? "Das Erstellen der Öffnung kann nicht übernommene Eigenschafts- oder Geometrieeingaben verwerfen. Fortfahren?" : "Creating the opening may discard unapplied property or geometry input. Continue?";
  diagnosticKeep.textContent = labels[locale].findingKeep;
  diagnosticDiscard.textContent = locale === "de" ? "Fortfahren" : "Continue";
  diagnosticDialog.showModal();
  diagnosticKeep.focus();
}
openingForm.onsubmit = event => {`);
  replace(`  const target = openingMode === "edit" ? openingRead : undefined;
  const retainedHistory`, `  const target = openingMode === "edit" ? openingRead : undefined;
  if (openingMode !== \"edit\" && !resumingOpening && openingOtherDraftsPending(current)) { requestOpeningDraft(current); return; }
  const retainedHistory`);
  return input;
}
