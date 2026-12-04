import { describe, expect, test } from "vitest";
import { GUMBALL_DRAG_END_EVENTS, gumballDragEndPointerState, gumballHighlightKind } from "./🟦️.ts";
import dragEndCases from "./drag-end.cases.json" with { type: "json" };

describe("gumball axis guide after a drag", () => {
  test("a dragged handle's guide is drawn only while dragging, and nothing is highlighted once the drag ends", () => {
    expect(gumballHighlightKind("moveX", "moveX")).toBe("moveX");
    expect(gumballHighlightKind("scaleY", "moveX")).toBe("scaleY");
    expect(gumballHighlightKind(null, "moveX")).toBe("moveX");
    const settled = gumballDragEndPointerState("pointerup");
    expect(gumballHighlightKind(settled.active, settled.hovered)).toBeNull();
  });

  test("only a pointer release commits the drag", () => {
    expect(GUMBALL_DRAG_END_EVENTS.map(event => ({ event, cancelReason: gumballDragEndPointerState(event).cancelReason }))).toEqual(dragEndCases);
  });
});
