/** 🔤️ Parses a bounded original wire frame with the same unique-member rule as the native codec. */
export function parseOriginalWireJson(text: string): unknown {
  const maximumBytes = 131072;
  if (text.length > maximumBytes || new TextEncoder().encode(text).length > maximumBytes) return;
  try {
    const value: unknown = JSON.parse(text);
    const objects: Set<string>[] = [];
    let quoted = "";
    for (const [token] of text.matchAll(/"(?:\\[\s\S]|[^"\\])*"|[{}:]/g)) {
      if (token === "{") objects.push(new Set());
      else if (token === "}") objects.pop();
      else if (token === ":") {
        const key: string = JSON.parse(quoted);
        const members = objects[objects.length - 1]!;
        if (members.has(key)) return;
        members.add(key);
      } else quoted = token;
    }
    return value;
  } catch { return; }
}
