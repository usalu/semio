import { expect, test } from "bun:test";
import cases from "./🔣️cases.json";
import { parseSignedOriginalMediaPreview } from "../../../../📦️packages/🟦️typescript/🌐️browser-bundle/🎯️action-handoff/🟦️.ts";

test.each(cases)("preview validation: $name", ({ value, valid }) => {
  if (valid) {
    const parsed = parseSignedOriginalMediaPreview(value);
    expect(parsed).toEqual(value);
    expect(parsed.bytes).not.toBe(value.bytes);
  } else expect(() => parseSignedOriginalMediaPreview(value)).toThrow("signed-original-media.invalid-preview");
});
