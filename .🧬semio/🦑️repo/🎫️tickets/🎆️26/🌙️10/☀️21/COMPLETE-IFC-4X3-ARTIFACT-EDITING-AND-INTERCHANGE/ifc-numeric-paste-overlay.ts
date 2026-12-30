/** 📋 Preserves the previous IFC scalar draft when a paste cannot fit unmodified. */
import assert from "node:assert/strict";

export function applyNumericPasteGuard(source: string): string {
  const marker = "propertyForm.onsubmit = event => {";
  assert.equal(source.split(marker).length, 2);
  return source.replace(marker, () => `propertyNumber.onpaste = event => {
  if (!locale || propertyNumber.readOnly || propertyNumber.disabled || !event.clipboardData) return;
  const pasted = event.clipboardData.getData("text/plain");
  const start = propertyNumber.selectionStart ?? 0;
  const end = propertyNumber.selectionEnd ?? start;
  const width = propertyNumber.value.length - (end - start) + pasted.length;
  const code = width > propertyNumber.maxLength ? "property.numeric-length" :
    /[\\r\\n]/u.test(pasted) ? (selectedProperty()?.kind === "integer" ? "property.integer" : "property.real") : undefined;
  if (!code) return;
  event.preventDefault();
  setStatus("error", propertyInputErrors.get(code)?.[locale]);
};

${marker}`);
}
