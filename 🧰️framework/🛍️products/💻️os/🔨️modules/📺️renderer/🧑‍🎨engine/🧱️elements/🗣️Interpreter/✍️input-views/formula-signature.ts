/** 🧮️ Finds the innermost known call and its active argument at a formula caret. */
export function formulaSignature(value: string, caret: number, signatures: Readonly<Record<string, readonly string[]>>): { name: string; argument: number; parameters: readonly string[] } | null {
  if (!value.startsWith("=") || caret < 1 || caret > value.length) return null;
  const stack: { name: string | null; argument: number }[] = [];
  let quote: string | null = null;
  for (let i = 1; i < caret; i++) {
    const char = value[i];
    if (quote) {
      if (char === quote) { if (value[i + 1] === quote && i + 1 < caret) i++; else quote = null; }
      continue;
    }
    if (char === '"' || char === "'") { quote = char; continue; }
    if (char === "(") {
      const name = /([A-Za-z_][A-Za-z0-9_.]*)\s*$/.exec(value.slice(0, i))?.[1].toUpperCase().replace(/^(?:_XLFN\.|_XLWS\.)+/, "") ?? null;
      stack.push({ name, argument: 0 });
    } else if (char === "{") stack.push({ name: null, argument: 0 });
    else if (char === ")" || char === "}") stack.pop();
    else if ((char === "," || char === ";") && stack.length) stack[stack.length - 1].argument++;
  }
  for (let i = stack.length - 1; i >= 0; i--) {
    const call = stack[i];
    if (call.name && signatures[call.name]) return { name: call.name, argument: call.argument, parameters: signatures[call.name] };
  }
  return null;
}

/** 🏷️ Localizes argument names while preserving optional and variadic notation. */
export function signatureLabel(parameter: string, labels: Readonly<Record<string, string>>): string {
  const match = /^(\[?)([^\]…]+)(\]?)(…?)$/.exec(parameter);
  return match ? match[1] + (labels[match[2]] ?? match[2]) + match[3] + match[4] : parameter;
}
