import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
const schema = JSON.parse(readFileSync(resolve(process.cwd(), "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🧬️schema/🪪️document-witness/🔣️.json"), "utf8"));
test("actual witness schema U64 pattern agrees with independent integer bounds", () => {
  const pattern = new RegExp(schema.$defs.U64.pattern);
  for (const value of ["0", "1", "9007199254740993", "18446744073709551615", "18446744073709551616", "01", "-1", "+1", "1.0", ""]) {
    const expected = /^(0|[1-9][0-9]*)$/.test(value) && BigInt(value) <= (1n << 64n) - 1n;
    expect(pattern.test(value)).toBe(expected);
  }
});
