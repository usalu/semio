/** 🧾️ A refused input's ledger detail keeps the fault message next to its code; cases are shared in the sibling JSON fixture. */
import { expect, test } from "bun:test";
import fixture from "./🔣️.json" with { type: "json" };
import { faultRefusalDetailV1 } from "../../🟦️.ts";

for (const row of fixture.cases as readonly { name: string; code: string; message?: string; detail: string }[]) {
  test(row.name, () => expect(faultRefusalDetailV1(row.code, row.message)).toBe(row.detail));
}

test("the detail matches a plain template-literal reference", () => {
  for (const row of fixture.cases as readonly { code: string; message?: string }[]) {
    const reference = row.message ? (row.message === row.code ? row.code : [row.code, row.message].join(": ")) : row.code;
    expect(faultRefusalDetailV1(row.code, row.message)).toBe(reference);
  }
});
