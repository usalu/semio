/** ⌨️ The saved viewport passes the same camera gestures as the live viewport. */
import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import { lastPictureKeyPassesV1 } from "../../🖼️last-picture/🟦️.tsx";
import { routeWorldViewportKeyV1 } from "../../⌨️keyboard/🟦️.ts";
import cases from "./camera-key.json";

for (const row of cases) test(row.key + " alt=" + row.alt, () => {
  const dom = new JSDOM("<div tabindex=0></div>");
  const host = dom.window.document.querySelector("div")!;
  const event = new dom.window.KeyboardEvent("keydown", { key: row.key, altKey: row.alt, shiftKey: row.shift, ctrlKey: row.ctrl === true, metaKey: row.meta === true, bubbles: true, cancelable: true });
  let camera = false;
  host.addEventListener("keydown", (received) => { camera = routeWorldViewportKeyV1(received, host, null, false, false).kind === "camera"; });
  host.dispatchEvent(event);
  const target = { control: false, field: false, window: true };
  expect(camera).toBe(row.pass);
  expect(lastPictureKeyPassesV1(event, target)).toBe(row.pass);
  dom.window.close();
});
