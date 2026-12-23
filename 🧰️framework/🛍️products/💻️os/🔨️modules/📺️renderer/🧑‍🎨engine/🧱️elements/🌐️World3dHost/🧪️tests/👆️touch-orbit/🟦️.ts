/** 👆️ One finger on a claimed press draws and does not turn the camera; the next unclaimed press orbits again. */
import { renderHook } from "@testing-library/react";
import { expect, it } from "vitest";
import { useWorldOrbitRightMouseBindings } from "@semio-tech/framework/infinite/world/r3f";

it("withholds one-finger orbit from a press the host claims and restores it on release", () => {
  const element = document.createElement("div");
  document.body.append(element);
  const controls = { mouseButtons: { LEFT: 0, MIDDLE: 0, RIGHT: null }, touches: { ONE: 0, TWO: 2 } as { ONE?: number; TWO: number } };
  let claimed = true;
  renderHook(() => useWorldOrbitRightMouseBindings(controls, element, { onLeftPointerDown: () => !claimed }));
  const fire = (type: string, pointerType: string) => {
    const event = new MouseEvent(type, { bubbles: true, button: type === "pointercancel" ? -1 : 0 });
    Object.defineProperties(event, { pointerId: { value: 1 }, pointerType: { value: pointerType } });
    element.dispatchEvent(event);
  };
  for (const release of ["pointerup", "pointercancel"]) {
    fire("pointerdown", "touch");
    expect(controls.touches.ONE).toBeUndefined();
    fire(release, "touch");
    expect(controls.touches.ONE).toBe(0);
  }
  fire("pointerdown", "mouse");
  expect(controls.touches.ONE).toBe(0);
  fire("pointerup", "mouse");
  claimed = false;
  fire("pointerdown", "touch");
  expect(controls.touches.ONE).toBe(0);
});
