import { STAGED_FORM_LIMITS } from "./limits.ts";

const utf8 = new TextEncoder();
const malformedText = /[\uD800-\uDFFF]/u;

/** 📝️ Restores exact text from plain source-owned fragments within the staged form limits. */
export function stagedTextPrefill(value: unknown): string | undefined {
  if (!Array.isArray(value) || ![Array.prototype, null].includes(Object.getPrototypeOf(value))) return undefined;
  if (value.length >= STAGED_FORM_LIMITS.nodes || Reflect.ownKeys(value).length !== value.length + 1) return undefined;
  const fragments: string[] = [];
  let minimum = 1;
  for (let index = 0; index < value.length; index++) {
    const entry = Object.getOwnPropertyDescriptor(value, index);
    if (!entry?.enumerable || !("value" in entry) || typeof entry.value !== "string") return undefined;
    minimum += entry.value.length + 3;
    if (minimum > STAGED_FORM_LIMITS.utf8Bytes || malformedText.test(entry.value)) return undefined;
    fragments.push(entry.value);
  }
  const serialized = JSON.stringify(fragments);
  const limit = STAGED_FORM_LIMITS.utf8Bytes;
  if (serialized.length > limit || serialized.length * 3 > limit && utf8.encode(serialized).length > limit) return undefined;
  return fragments.join("");
}
