/** 🎮️ A running tool's pane stays readable: written values and plane names are shown whole, in the colour of the active surface. */
import { describe, expect, it } from "vitest";
import { isWideTextIcon } from "../../../🔣️Icons/🟦️.tsx";
import { compactControlName, compactControlText } from "../../🟦️.tsx";

const written = (text: string) => ({ kind: "text" as const, text });

describe("engagement text options", () => {
  it("shows an axis pair alone and keeps the full name", () => {
    for (const [full, short] of [["Ground plane (XY)", "XY"], ["Front plane (XZ)", "XZ"], ["Seitenebene (YZ)", "YZ"]]) {
      const compact = compactControlText(written(full!));
      expect(compact).toEqual({ icon: written(short!), name: full });
      expect(compactControlName(compact.name)).toEqual({ "aria-label": full, title: full });
    }
  });

  it("leaves a typed value and a catalogue icon as they are", () => {
    const value = written("Length: 2.369 m (≥ 0 m)");
    expect(compactControlText(value)).toEqual({ icon: value });
    expect(compactControlText("box")).toEqual({ icon: "box" });
    expect(compactControlName(undefined)).toEqual({});
  });

  it("grows the box of any text longer than two characters", () => {
    expect(isWideTextIcon(written("XY"))).toBe(false);
    expect(isWideTextIcon(written("Length: 2.369 m"))).toBe(true);
    expect(isWideTextIcon("box")).toBe(false);
  });

  it("has dark text on the active surface above the WCAG AA ratio", () => {
    const luminance = (hex: string) => {
      const [r, g, b] = [1, 3, 5].map((at) => parseInt(hex.slice(at, at + 2), 16) / 255).map((c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4));
      return 0.2126 * r! + 0.7152 * g! + 0.0722 * b!;
    };
    expect((luminance("#ff344f") + 0.05) / (luminance("#001117") + 0.05)).toBeGreaterThanOrEqual(4.5);
  });
});
