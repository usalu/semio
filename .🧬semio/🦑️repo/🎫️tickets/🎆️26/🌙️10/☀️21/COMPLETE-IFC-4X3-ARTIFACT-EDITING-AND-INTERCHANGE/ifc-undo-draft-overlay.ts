export function source(input: string): string {
  const replace = (before: string, after: string) => {
    if (input.split(before).length !== 2) throw Error("history draft anchor");
    input = input.replace(before, () => after);
  };
  replace(`findingInspect: "Inspect", propertyDirty:`, `historyDraftLimit: "Input is too large to safely undo or redo; shorten or apply it first.", historyStale: "The history request is no longer current.", findingInspect: "Inspect", propertyDirty:`);
  replace(`findingInspect: "Untersuchen", propertyDirty:`, `historyDraftLimit: "Die Eingabe ist für Rückgängig oder Wiederholen zu groß; kürzen oder übernehmen Sie sie zuerst.", historyStale: "Die Verlaufsanforderung ist nicht mehr aktuell.", findingInspect: "Untersuchen", propertyDirty:`);
  replace(`function capturedNavigationChange(event:Event,target:HTMLElement):boolean {`, `type HistoryIntent = { owner: Model; source: Model["source"]; view: Preview | undefined; edit: object; selected: string; generation: number; draftEpoch: number; textEpoch: number; draft: DiagnosticDraftSnapshot; documentText: string; kind: "undoing" | "redoing"; origin: HTMLButtonElement };
let historyIntent: HistoryIntent | undefined;
function capturedNavigationChange(event:Event,target:HTMLElement):boolean {`);
  replace(`  const intent=earlierIntent??propertyIntent??fieldIntent??ordinaryIntent??diagnosticIntent;\n  if(!intent||intent.draftEpoch`, `  const intent=historyIntent??earlierIntent??propertyIntent??fieldIntent??ordinaryIntent??diagnosticIntent;\n  if(!intent||intent.draftEpoch`);
  replace(`const intent=earlierIntent??propertyIntent??fieldIntent??ordinaryIntent??diagnosticIntent;earlierIntent=undefined;`, `const intent=historyIntent??earlierIntent??propertyIntent??fieldIntent??ordinaryIntent??diagnosticIntent;historyIntent=undefined;earlierIntent=undefined;`);
  replace(`function settleSelectionIntent(accept:boolean):void {if(earlierIntent)`, `function settleSelectionIntent(accept:boolean):void {if(historyIntent){settleHistoryIntent(accept);return;}if(earlierIntent)`);
  replace(`undo.onclick = () => replayEdit("undoing");
redo.onclick = () => replayEdit("redoing");`, `function settleHistoryIntent(accept: boolean): void {
  const intent = historyIntent;
  historyIntent = undefined;
  if (diagnosticDialog.open) diagnosticDialog.close();
  if (!intent) return;
  const draft = captureDiagnosticDraft();
  const fresh = intent.origin.isConnected && !intent.origin.disabled && model === intent.owner && intent.owner.source === intent.source && editIdentity === intent.edit && committedEntity === intent.selected && entity.value === intent.selected && (intent.owner.typePreview?.view ?? placedPreview(intent.owner)) === intent.view && pickGeneration === intent.generation && diagnosticDraftEpoch === intent.draftEpoch && textDraftEpoch === intent.textEpoch && documentName.value === intent.documentText && !!draft && sameDiagnosticDraft(intent.draft, draft) && !operation && !replaceModel.open && !draftChooser.open && !recoveryPanel.isOpen();
  if (accept && fresh) replayEdit(intent.kind);
  else { if (accept && !fresh) setStatus("historyStale"); if (intent.origin.isConnected) intent.origin.focus(); }
}
function requestHistory(kind: "undoing" | "redoing", origin: HTMLButtonElement): void {
  const owner = model;
  if (!owner || !locale || origin.disabled || operation || diagnosticDialog.open) return;
  if (!hasPendingTextEdit() && !diagnosticDraftPending(owner)) { replayEdit(kind); return; }
  const draft = captureDiagnosticDraft(), documentText = documentName.value;
  if (!draft || documentText.length > diagnosticDraftLimit) { setStatus("historyDraftLimit"); return; }
  historyIntent = { owner, source: owner.source, view: owner.typePreview?.view ?? placedPreview(owner), edit: editIdentity, selected: committedEntity, generation: pickGeneration, draftEpoch: diagnosticDraftEpoch, textEpoch: textDraftEpoch, draft, documentText, kind, origin };
  diagnosticMessage.textContent = locale === "de" ? "Rückgängig oder Wiederholen kann nicht übernommene Eingaben verwerfen. Fortfahren?" : "Undo or redo may discard unapplied input. Continue?";
  diagnosticKeep.textContent = labels[locale].findingKeep;
  diagnosticDiscard.textContent = locale === "de" ? "Fortfahren" : "Continue";
  diagnosticDialog.showModal();
  diagnosticKeep.focus();
}
undo.onclick = () => requestHistory("undoing", undo);
redo.onclick = () => requestHistory("redoing", redo);`);
  return input;
}
