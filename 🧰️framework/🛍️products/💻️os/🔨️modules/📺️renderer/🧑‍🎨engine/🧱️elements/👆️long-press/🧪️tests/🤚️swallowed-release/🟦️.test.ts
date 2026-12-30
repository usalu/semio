/** 🤚️ A release the surface's own listeners never see, as when its input is held behind a pending command, still ends the finger: the next long press opens its menu. */
import { JSDOM } from "jsdom";
import { expect, test } from "bun:test";
import { attachTouchContextMenuV1 } from "../../🟦️.ts";

test("a swallowed release does not leave a finger down", async () => {
  const { window } = new JSDOM("<div id=surface><canvas></canvas></div>");
  Object.assign(globalThis, { window, document: window.document, Element: window.Element, HTMLElement: window.HTMLElement, Node: window.Node, MouseEvent: window.MouseEvent });
  const surface = window.document.getElementById("surface") as unknown as HTMLElement;
  const canvas = surface.firstElementChild!;
  let menus = 0;
  surface.addEventListener("pointerup", (event) => event.stopImmediatePropagation(), true);
  surface.addEventListener("contextmenu", () => void menus++);
  const detach = attachTouchContextMenuV1(surface, { holdMs: 5, slopPx: 10 });
  const press = async (pointerId: number) => {
    for (const type of ["pointerdown", "pointerup"]) {
      const event = new window.MouseEvent(type, { bubbles: true, clientX: 4, clientY: 4 });
      Object.defineProperties(event, { pointerType: { value: "touch" }, pointerId: { value: pointerId } });
      canvas.dispatchEvent(event);
      if (type === "pointerdown") await new Promise((resolve) => setTimeout(resolve, 20));
    }
  };
  await press(1);
  await press(2);
  await press(3);
  detach();
  expect(menus).toBe(3);
});
