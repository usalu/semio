import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import fixture from "../🧫️fixtures/🔣️.json";
import { surfaceControlProps } from "../../🟦️.ts";

test("surface controls keep gestures out of their owning canvas", () => {
  const dom = new JSDOM("<div id=parent><button id=control>Play</button></div>");
  const parent = dom.window.document.getElementById("parent")!, control = dom.window.document.getElementById("control")!;
  for (const [type, name] of fixture.events) {
    let parentHits = 0, controlHits = 0;
    const parentHandler = () => { parentHits++; }, controlHandler = (event: Event) => { controlHits++; surfaceControlProps[name as keyof typeof surfaceControlProps](event); };
    parent.addEventListener(type!, parentHandler); control.addEventListener(type!, controlHandler);
    control.dispatchEvent(new dom.window.Event(type!, { bubbles: true, cancelable: true }));
    expect([controlHits, parentHits]).toEqual([1, 0]);
    parent.removeEventListener(type!, parentHandler); control.removeEventListener(type!, controlHandler);
  }
  dom.window.close();
});
