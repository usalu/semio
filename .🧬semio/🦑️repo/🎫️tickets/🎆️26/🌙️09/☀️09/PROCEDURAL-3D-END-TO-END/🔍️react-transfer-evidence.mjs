/** 🪪️ Accepts only the completed transfer evidence for this exact mounted run. */
export function reactTransferEvidence({ expected, actual, rows, modified, now }) {
  if (!expected || JSON.stringify(expected) !== JSON.stringify(actual) || !Number.isFinite(expected.started) || !Number.isFinite(modified) || modified < expected.started || modified > now || !Array.isArray(rows) || rows.length !== 2) return false;
  const transfer = rows.filter(row => row.id === "9-export-import-reload");
  const errors = rows.filter(row => row.id === "page-errors");
  if (transfer.length !== 1 || errors.length !== 1 || rows.some(row => row.ok !== true || row.status !== "pass")) return false;
  const detail = transfer[0].detail;
  return detail?.source?.ok === true && Number.isFinite(detail.export?.bytes) && detail.export.bytes > 0 && detail.reopen?.ok === true && detail.reopen.geometry?.ok === true && detail.reload?.persisted === true && detail.reload.geometry?.ok === true && Array.isArray(errors[0].detail) && errors[0].detail.length === 0;
}
