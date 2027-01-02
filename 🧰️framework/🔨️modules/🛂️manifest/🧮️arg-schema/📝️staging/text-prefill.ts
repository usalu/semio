/** 📏️ The same bounds as the binding schema's `TextPrefill` and the native `StagedTextParts`. */
export const STAGED_TEXT_PREFILL_BYTES = 1024;
const PART_BYTES = 512;
const PARTS = 3;
const utf8 = new TextEncoder();
const malformedText = /[\uD800-\uDFFF]/u;

/** 📝️ Restores exact text from plain source-owned parts that the native staging admits. */
export function stagedTextPrefill(value: unknown): string | undefined {
  if (!Array.isArray(value) || ![Array.prototype, null].includes(Object.getPrototypeOf(value))) return undefined;
  if (value.length < 1 || value.length > PARTS || Reflect.ownKeys(value).length !== value.length + 1) return undefined;
  let text = "", bytes = 0;
  for (let index = 0; index < value.length; index++) {
    const entry = Object.getOwnPropertyDescriptor(value, index);
    if (!entry?.enumerable || !("value" in entry) || typeof entry.value !== "string") return undefined;
    const part = entry.value;
    if (part.length > PART_BYTES || (part === "" && value.length !== 1) || malformedText.test(part)) return undefined;
    const length = utf8.encode(part).length;
    bytes += length;
    if (length > PART_BYTES || bytes > STAGED_TEXT_PREFILL_BYTES) return undefined;
    text += part;
  }
  return text;
}
