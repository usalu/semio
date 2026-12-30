/** 🫧️ During a switch: what the page sends by itself is dropped without a word; what a person does is still refused in words. */
import { describe, expect, it } from "vitest";
import { documentSwitchAdmissionV1, toldWhenDroppedV1 } from "../../🟦️.ts";
import law from "./🔣️.json" with { type: "json" };

describe("input while another document is being opened", () => {
  for (const row of law.inputs) {
    it(`${row.kind}: ${row.admission}`, () => {
      expect(documentSwitchAdmissionV1({ action: row.action, origin: "user", cancellation: false, args: row.args })).toBe(row.admission);
      if (row.admission === "drop") expect(toldWhenDroppedV1(row.action, "user") && !/PointerMove$/u.test(row.action)).toBe(false);
    });
  }
});
