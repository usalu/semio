import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import cases from "./cases.json";
import { escapeLeavesUtilityV1, gestureWindowV1, registerGestureProbeV1 } from "../🟦️.ts";
import { hoveredWindowIdV1 } from "../../⌨️window-scope/🟦️.ts";

test("gesture selection respects candidate order and live owners", () => {
  const a = registerGestureProbeV1("active", () => ({ running: true, cycle: false }));
  const b = registerGestureProbeV1("second", () => ({ running: true, cycle: false }));
  for (const row of cases) expect(gestureWindowV1(row.candidates)).toBe(row.expected);
  a(); expect(gestureWindowV1(["active", "second"])).toBe("second"); b();
  expect(gestureWindowV1(["second"])).toBeNull();
});
test("hovered window belongs to the shell root", () => {
  const { window } = new JSDOM("<div id=root><div data-window-instance-id=outer><div data-window-instance-id=inner></div></div></div><div data-window-instance-id=foreign></div>");
  const root = window.document.querySelector("#root")!;
  expect(hoveredWindowIdV1(root)).toBeNull();
  root.querySelector("[data-window-instance-id=inner]")!.dispatchEvent(new window.MouseEvent("mouseover", { bubbles: true }));
  expect(hoveredWindowIdV1(root)).toBe("inner");
  window.close();
});

test("escape leaves an armed tool, but the resting select tool hands it to the app", () => {
  expect([undefined, null, "", "select", "drawPoint", "terrainRaise"].map((utility) => escapeLeavesUtilityV1(utility))).toEqual([false, false, false, false, true, true]);
});
