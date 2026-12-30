import assert from "node:assert/strict";
const substitutions: readonly (readonly [string,string])[] = [
  [
    "let acceptedEdits = false;",
    "let acceptedEdits = false;\nlet loadedTextField = \"\";\nlet loadedDocumentName = \"\";\nlet unloadProtection = false;\nlet textDraftEpoch = 0;\nconst hasPendingTextEdit = () => model !== undefined && (name.value !== loadedTextField || documentName.value !== loadedDocumentName);"
  ],
  [
    "function updateAcceptedEdits(dirty: boolean): void {\n  if (acceptedEdits === dirty) return;\n  acceptedEdits = dirty;\n  if (dirty) window.addEventListener(\"beforeunload\", protectUnsavedEdits);\n  else window.removeEventListener(\"beforeunload\", protectUnsavedEdits);\n}",
    "function refreshUnloadProtection(): void {\n  const active = acceptedEdits || hasPendingTextEdit();\n  if (unloadProtection === active) return;\n  unloadProtection = active;\n  if (active) window.addEventListener(\"beforeunload\", protectUnsavedEdits);\n  else window.removeEventListener(\"beforeunload\", protectUnsavedEdits);\n}\nfunction updateAcceptedEdits(dirty: boolean): void {\n  acceptedEdits = dirty;\n  refreshUnloadProtection();\n}\nfunction textDraftChanged(): void {\n  textDraftEpoch++;\n  refreshUnloadProtection();\n}\nname.addEventListener(\"input\", textDraftChanged);\ndocumentName.addEventListener(\"input\", textDraftChanged);\nfunction showLoadedDocumentName(value: string): void {\n  documentName.value = value;\n  loadedDocumentName = documentName.value;\n  refreshUnloadProtection();\n}"
  ],
  [
    "  name.value = slot?.value ?? \"\";\n  updateControls();",
    "  name.value = slot?.value ?? \"\";\n  loadedTextField = name.value;\n  refreshUnloadProtection();\n  updateControls();"
  ],
  [
    "  if (draft !== undefined) name.value = draft;",
    "  if (draft !== undefined) name.value = draft;\n  refreshUnloadProtection();"
  ],
  [
    " if (!model || !acceptedEdits) { void openSource(read); return; }",
    " if (!model || (!acceptedEdits && !hasPendingTextEdit())) { void openSource(read); return; }"
  ],
  ["  const fileName = next.fileName?.[0];\n  documentName.value = fileName?.kind === \"string\" ? fileName.value : \"\";","  const fileName = next.fileName?.[0];\n  showLoadedDocumentName(fileName?.kind === \"string\" ? fileName.value : \"\");"],
  ["      const fileName = current.fileName[0];\n      documentName.value = fileName?.kind === \"string\" ? fileName.value : \"\";","      const fileName = current.fileName[0];\n      showLoadedDocumentName(fileName?.kind === \"string\" ? fileName.value : \"\");"],
  ["    documentName.value = change.value;","    showLoadedDocumentName(change.value);"],
  ["let pendingReplacement: { current: Model; edit: object; read:","let pendingReplacement: { current: Model; edit: object; textEpoch: number; read:"],
  ["pending && model === pending.current && editIdentity === pending.edit && !draftChooser.open","pending && model === pending.current && editIdentity === pending.edit && textDraftEpoch === pending.textEpoch && !draftChooser.open"],
  ["pendingReplacement = { current: model, edit: editIdentity, read, origin };","pendingReplacement = { current: model, edit: editIdentity, textEpoch: textDraftEpoch, read, origin };"]
];
export function protectPendingTextFields(source: string): string {
  for (const [before, after] of substitutions) {
    assert.equal(source.split(before).length, 2, "Text draft anchor changed: " + before.slice(0, 80));
    source = source.replace(before, () => after);
  }
  return source;
}
