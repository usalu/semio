/** 🔎️ Confirms the exported document replaced the intervening document. */
export function observedExchange(rows: string, expected: string, intervening: string): boolean {
  return expected.length > 0 && intervening.length > 0 && expected !== intervening && rows.includes(expected) && !rows.includes(intervening);
}
