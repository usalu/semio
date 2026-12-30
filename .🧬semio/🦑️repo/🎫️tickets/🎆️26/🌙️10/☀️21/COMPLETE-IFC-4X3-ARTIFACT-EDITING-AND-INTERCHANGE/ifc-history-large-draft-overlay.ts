export function source(input: string): string {
  const replace = (before: string, after: string) => {
    if (input.split(before).length !== 2) throw Error("history large draft anchor");
    input = input.replace(before, () => after);
  };
  replace(`const diagnosticDraftLimit=65536;
function captureDiagnosticDraft():DiagnosticDraftSnapshot|undefined`, `const diagnosticDraftLimit=65536;
const historyDraftLimit=131072;
function captureDiagnosticDraft(limit=diagnosticDraftLimit):DiagnosticDraftSnapshot|undefined`);
  const start = input.indexOf("function captureDiagnosticDraft("), end = input.indexOf("function sameDiagnosticDraft(", start);
  if (start < 0 || end < 0) throw Error("history draft capture scope");
  const capture = input.slice(start, end);
  if (capture.split("size>diagnosticDraftLimit").length !== 3) throw Error("history draft limit anchors");
  input = input.slice(0, start) + capture.replaceAll("size>diagnosticDraftLimit", "size>limit") + input.slice(end);
  replace(`function settleHistoryIntent(accept: boolean): void {
  const intent = historyIntent;
  historyIntent = undefined;
  if (diagnosticDialog.open) diagnosticDialog.close();
  if (!intent) return;
  const draft = captureDiagnosticDraft();`, `function settleHistoryIntent(accept: boolean): void {
  const intent = historyIntent;
  historyIntent = undefined;
  if (diagnosticDialog.open) diagnosticDialog.close();
  if (!intent) return;
  const draft = captureDiagnosticDraft(historyDraftLimit - intent.documentText.length);`);
  replace(`  const draft = captureDiagnosticDraft(), documentText = documentName.value;
  if (!draft || documentText.length > diagnosticDraftLimit) { setStatus("historyDraftLimit"); return; }`, `  const documentText = documentName.value;
  const draft = captureDiagnosticDraft(historyDraftLimit - documentText.length);
  if (!draft) { setStatus("historyDraftLimit"); return; }`);
  return input;
}
