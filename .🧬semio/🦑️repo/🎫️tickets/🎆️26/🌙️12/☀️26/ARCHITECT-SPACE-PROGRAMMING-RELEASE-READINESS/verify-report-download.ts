import assert from "node:assert/strict";

/** 🧾 Verifies the selected saved report's UTF-8 download against its visible executive summary. */
export function requireSelectedReportTextV1(data: Uint8Array, heading: string, bullet: string): void {
  const text = new TextDecoder("utf-8", { fatal: true }).decode(data);
  const titleEnd = text.indexOf("\n");
  assert.ok(titleEnd > 0 && text.slice(0, titleEnd).trim(), "The downloaded report has no title.");
  const overview = text.indexOf(`\n\n${heading}\n`, titleEnd);
  assert.ok(overview >= titleEnd, "The downloaded report has no localized overview heading.");
  assert.ok(text.includes(`\n- ${bullet}\n`, overview + heading.length + 3), "The downloaded report differs from the selected overview.");
}
