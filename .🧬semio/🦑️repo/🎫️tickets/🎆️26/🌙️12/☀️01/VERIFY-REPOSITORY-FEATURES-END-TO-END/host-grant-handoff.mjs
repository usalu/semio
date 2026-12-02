/** 🧮️ Projects one effective ledger from physical grants and a freshly verified process identity. */
export function effectiveGrants(rows, observed) {
  if (!observed || !Number.isSafeInteger(observed.pid) || !Number.isSafeInteger(observed.startMs) || observed.startMs <= 0 || !Number.isSafeInteger(observed.bootAtMs)) return [...rows];
  const same = row => row.pid === observed.pid && row.startMs === observed.startMs && row.bootAtMs === observed.bootAtMs;
  if (!rows.some(row => row.operation !== "unadmitted-run" && same(row))) return [...rows];
  return rows.filter(row => row.operation !== "unadmitted-run" || !same(row));
}
