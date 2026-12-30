type Row = Record<string, any>;

/** 🧾 Rejects missing, duplicate or failed command and saved-file evidence. */
export function validateEvidence(rows: Row[], ids: readonly string[]): string[] {
  const errors: string[] = [];
  for (const id of [...ids, "save"]) {
    if (rows.filter(row => row.id === id).length !== 1) errors.push(`expected exactly one ${id} row`);
  }
  for (const row of rows) {
    if (row.error || row.selectFailed || row.wrong || String(row.check ?? "").startsWith("FAILED") ||
        row.drawnOnlyAfterMoving || (Array.isArray(row.faults) && row.faults.length)) errors.push(`${row.id}: ${JSON.stringify(row)}`);
  }
  const save = rows.find(row => row.id === "save");
  if (!save || save.checks !== ids.length || !Array.isArray(save.savedFailed) || save.savedFailed.length ||
      !Array.isArray(save.savedPassed) || ids.some(id => !save.savedPassed.includes(id))) errors.push("saved workbook assertions incomplete or failed");
  return errors;
}
