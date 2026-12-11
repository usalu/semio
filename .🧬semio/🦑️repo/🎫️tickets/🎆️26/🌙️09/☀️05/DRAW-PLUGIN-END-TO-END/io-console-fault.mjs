/** 🎯️ Classifies one browser console message for the I/O journey. */
export function isIoConsoleFault(type, text) {
  if (type === "warning" || type === "error") return true;
  if (type === "debug" && /^input #\d+ setCamera refused: dispatch-failed \(tick window=drawing-composite\) — interactive-job\.cancelled$/.test(text)) return false;
  return /refused:|dispatch-failed|undeclared|import-failed|export-failed/.test(text);
}

/** 📂 Matches the explicit rejection exercised by a foreign archive picker sample. */
export function isExpectedArchiveRefusal(type, text, file) {
  return typeof file === "string" && type === "warning"
    && text.split("\n", 1)[0] === `[os-shell] shell.documentTransfer.import-unreadable ${file} Error: document archive: unsupported or missing version`;
}
