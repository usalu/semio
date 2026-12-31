/** 📏 Summarizes pinned startup resources already observed by the browser. */
export function summarizeStartupResources(rows, origin) {
  const totals = { resources: 0, transferredBytes: 0, encodedBodyBytes: 0, decodedBodyBytes: 0, zeroTransferResources: 0 };
  for (const row of rows) {
    if (new URL(row.name).origin !== origin) continue;
    totals.resources++;
    totals.transferredBytes += row.transferSize;
    totals.encodedBodyBytes += row.encodedBodySize;
    totals.decodedBodyBytes += row.decodedBodySize;
    if (row.transferSize === 0 && row.encodedBodySize > 0) totals.zeroTransferResources++;
  }
  return totals;
}
