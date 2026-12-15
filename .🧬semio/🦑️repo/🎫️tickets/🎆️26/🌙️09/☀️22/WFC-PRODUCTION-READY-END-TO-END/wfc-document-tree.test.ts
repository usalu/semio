import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import { JSDOM } from "jsdom";

const source = readFileSync(new URL("./wfc-browser-scenario.ts", import.meta.url), "utf8");
const match = source.match(/export function documentTreeObservation\(\): unknown \{([\s\S]*?)\n\}/u);
if (!match) throw Error("document observation missing");
const script = new Bun.Transpiler({ loader: "ts" }).transformSync("function observe(): unknown {" + match[1] + "\n}\nreturn observe();");

test.each([["Tiles", "wfc-wfc2d-artifact.tiles"], ["Kacheln", "wfc-wfc3d-artifact.tiles"]])("records visible %s tree without claiming an absent virtual row", (heading, section) => {
  const dom = new JSDOM(`<div id="framework.panelTab.framework.panel.artifact"><div data-slot="tree-section-row" role="button" aria-expanded="true" id="${section}">${heading}</div><div data-slot="tree-item-row" role="treeitem" id="panel:framework.panel.artifact/tile:scenario-tile"><span>Scenario</span><span>Weight 2</span></div></div>`);
  const read = () => new Function("document", script)(dom.window.document);
  expect(read().rows.map((row: { text: string }) => row.text)).toEqual([heading, "ScenarioWeight 2"]);
  expect(read().rows[1].id).toBe("panel:framework.panel.artifact/tile:scenario-tile");
  expect(read().scenario.exactText).toEqual(["Scenario"]);
  dom.window.document.querySelector('[role="treeitem"]')!.remove();
  expect(read().rows.map((row: { text: string }) => row.text)).toEqual([heading]);
});

test("captures both sides of reconnect", () => {
  expect(source).toContain('observeDocumentTiles(variant, "before-reconnect")');
  expect(source).toContain('observeDocumentTiles(variant, "after-reconnect")');
});
