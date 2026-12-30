import { expect, test } from "vitest";
import { gestureWindowV1, registerGestureProbeV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⌨️gesture-keys/🟦️.ts";
import { hoveredWindowIdV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⌨️window-scope/🟦️.ts";

test("routes the first running registered gesture and releases ownership", () => {
  const removeA = registerGestureProbeV1("a", () => ({ running: true, cycle: false }));
  const removeB = registerGestureProbeV1("b", () => ({ running: true, cycle: false }));
  try { expect(gestureWindowV1([null, "b", "a"])).toBe("b"); removeB(); expect(gestureWindowV1(["b", "a"])).toBe("a"); }
  finally { removeA(); removeB(); }
  expect(gestureWindowV1(["a", undefined])).toBeNull();
});

test("uses the deepest hovered window inside its supplied root", () => {
  const outer = document.createElement("div"), inner = document.createElement("div");
  outer.setAttribute("data-window-instance-id", "outer");
  inner.setAttribute("data-window-instance-id", "inner");
  const root = { querySelectorAll: (selector: string) => { expect(selector).toBe("[data-window-instance-id]:hover"); return [outer, inner]; } } as unknown as ParentNode;
  expect(hoveredWindowIdV1(root)).toBe("inner");
  expect(hoveredWindowIdV1(null)).toBeNull();
});
