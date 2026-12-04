/** 🎯️ Classifies one browser console message for the I/O journey. */
export function isIoConsoleFault(type, text) {
  if (type === "warning" || type === "error") return true;
  if (type === "debug" && /^input #\d+ setCamera refused: dispatch-failed \(tick window=drawing-composite\) — interactive-job\.cancelled$/.test(text)) return false;
  return /refused:|dispatch-failed|undeclared|import-failed|export-failed/.test(text);
}
