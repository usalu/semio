/** 🧪️ A chosen menu row and a finished gesture count as the person's input, hovering a row and streams do not. */
import { describe, expect, it } from "vitest";
import { mapContextMenuSpecs } from "../../🖱️surface-menu/🟦️.ts";
import { asPersonChoice, sceneInputOrigin } from "../🟦️.ts";

describe("person choice", () => {
  it("marks a selected menu row, nested ones too, but not a hovered one", () => {
    const seen: [string, string][] = [];
    const [row] = mapContextMenuSpecs([{ id: "a", label: "A", children: [{ id: "b", label: "B", action: "hullSelection", hoverAction: "previewHull" }] }] as never, (action) => void seen.push([action, sceneInputOrigin()]));
    const child = row!.children![0]!;
    child.onHover!();
    child.onSelect!(undefined as never);
    expect(seen).toEqual([["previewHull", "gesture"], ["hullSelection", "user"]]);
  });

  it("ends with its dispatch, also after a failure", () => {
    expect(asPersonChoice(() => asPersonChoice(sceneInputOrigin))).toBe("user");
    expect(() => asPersonChoice(() => { throw new Error("refused"); })).toThrow("refused");
    expect(sceneInputOrigin()).toBe("gesture");
  });
});
