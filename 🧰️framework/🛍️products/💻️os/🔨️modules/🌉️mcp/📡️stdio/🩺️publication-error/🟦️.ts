/** 🩺️ Renders a publication admission failure with the original failures it aggregates or was caused by, outermost first and bounded. */
export function publicationAdmissionErrorV1(error: unknown): string {
  const limit = 1024, seen = new Set<unknown>(), parts: string[] = [];
  let length = 0;
  const visit = (value: unknown): void => {
    if (length >= limit || (typeof value === "object" && value !== null && seen.has(value))) return;
    seen.add(value);
    let text = "unprintable error", nested: readonly unknown[] = [];
    try {
      text = String(value);
      if (value instanceof Error) nested = [...(value instanceof AggregateError ? value.errors : []), ...(value.cause === undefined ? [] : [value.cause])];
    } catch {}
    parts.push(text);
    length += text.length;
    for (const inner of nested) visit(inner);
  };
  visit(error);
  return parts.join(" <- ").slice(0, limit);
}
