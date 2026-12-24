const reported = new Set<string>();

/** 🚨️ A control without a translated name fails a test; a running app reports it once and stays usable. {@link https://www.w3.org/WAI/WCAG22/Understanding/name-role-value.html} */
export function reportMissingName(message: string): void {
  if (process.env.NODE_ENV === "test") throw new Error(message);
  if (reported.has(message)) return;
  reported.add(message);
  console.error(message);
}
