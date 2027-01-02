import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import fixture from "./shell-dom-focus.fixture.json";
import { dockWindowBodyV1, shellElementsV1, shellRootOfV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⌨️window-scope/dom.ts";

test("a dock query retains shell ownership and the active tab's exact panel", () => {
  const {document} = new JSDOM(fixture.html).window;
  const outer = document.querySelector('[data-shell-id="outer"]')!, inner = document.querySelector('[data-shell-id="inner"]')!;
  expect(shellRootOfV1(document.getElementById("outer-focus")!)).toBe(outer);
  expect(shellRootOfV1(document.getElementById("inner-focus")!)).toBe(inner);
  const scope = (root: Element) => root.querySelectorAll('[data-dock-window-host] button');
  expect([...scope(outer)].filter(element => element.closest("[data-shell-id]") === outer).map(element => element.id)).toEqual(fixture.expectedOuter);
  expect(shellElementsV1(outer, '[data-dock-window-host] button').map(element => element.id)).toEqual([...scope(outer)].filter(element => element.closest("[data-shell-id]") === outer).map(element => element.id));
  expect(shellElementsV1(inner, '[data-dock-window-host] button').map(element => element.id)).toEqual(fixture.expectedInner);
  expect(dockWindowBodyV1(outer, "weather")?.id).toBe(fixture.outerPanel);
  expect(dockWindowBodyV1(inner, "weather")?.id).toBe(fixture.innerPanel);
  expect(dockWindowBodyV1(outer, "absent")).toBeNull();
});
