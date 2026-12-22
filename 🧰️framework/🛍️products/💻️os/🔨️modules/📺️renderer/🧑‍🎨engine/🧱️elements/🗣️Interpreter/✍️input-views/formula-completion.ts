/** 🧮️ Finds a function identifier at the caret without entering quoted formula text. */
export function formulaCompletion(value: string, caret: number, names: readonly string[]): { start: number; end: number; candidates: string[] } | null {
  if (!value.startsWith("=") || caret < 1 || caret > value.length) return null;
  let quote: string | null = null;
  for (let i = 1; i < caret; i++) {
    const char = value[i];
    if (quote) {
      if (char === quote) { if (value[i + 1] === quote && i + 1 < caret) i++; else quote = null; }
    } else if (char === '"' || char === "'") quote = char;
  }
  if (quote) return null;
  let start = caret;
  let end = caret;
  while (start > 1 && /[A-Za-z0-9_.]/.test(value[start - 1])) start--;
  while (end < value.length && /[A-Za-z0-9_.]/.test(value[end])) end++;
  const storagePrefix = /^(?:_XLFN\.|_XLWS\.)+/i.exec(value.slice(start, caret))?.[0] ?? "";
  start += storagePrefix.length;
  const prefix = value.slice(start, caret).toUpperCase();
  if (!/^[A-Z_][A-Z0-9_.]*$/.test(prefix)) return null;
  const token = value.slice(start, end).toUpperCase();
  if (/^[A-Z]{1,3}[1-9][0-9]*$/.test(token) && !names.includes(token)) return null;
  const candidates = names.filter((name) => name.startsWith(prefix));
  return candidates.length ? { start, end, candidates } : null;
}
