/** 🛞️ The page keeps still under a surface with its own wheel.
 * @see ../🟦️.ts */
import { describe, expect, it } from "vitest";
import { ownWheel } from "../🟦️.ts";

const turned = (element: HTMLElement): boolean => {
  const event = new WheelEvent("wheel", { ctrlKey: true, deltaY: -120, bubbles: true, cancelable: true });
  element.dispatchEvent(event);
  return event.defaultPrevented;
};

describe("🛞️ a surface with its own wheel", () => {
  it("keeps the page from zooming, however often it is attached", () => {
    const [surface, other] = [document.createElement("div"), document.createElement("div")];
    ownWheel(surface);
    ownWheel(surface);
    ownWheel(null);
    expect([turned(surface), turned(other)]).toEqual([true, false]);
  });
});
