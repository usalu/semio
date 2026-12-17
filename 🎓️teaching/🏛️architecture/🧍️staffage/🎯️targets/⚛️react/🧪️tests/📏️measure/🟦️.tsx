/** 📏️ Measurement display scenarios. */
import { describe, expect, it } from "vitest";
import { length, mass, power } from "../../🔨️modules/📏️measure/🟦️.ts";

describe("human-readable measurements", () => {
  it("scales and localizes lengths, masses and powers", () => {
    expect(length(0.012345, "en")).toBe("1.23 cm");
    expect(length(0.012345, "de")).toBe("1,23 cm");
    expect(mass(0.00025, "en")).toBe("250 mg");
    expect(mass(1500, "en")).toBe("1.5 t");
    expect(power(999.9, "en")).toBe("1 kW");
    expect(power(0, "en")).toBe("0 W");
  });
});
