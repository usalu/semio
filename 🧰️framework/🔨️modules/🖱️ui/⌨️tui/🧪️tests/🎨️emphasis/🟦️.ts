import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import chromeSchema from "../../🧬️schema/🖼️chrome-emphasis/🔣️.json";
import chrome from "../🧫️fixtures/🖼️chrome-emphasis/🔣️.json";
import treeSchema from "../../🧬️schema/🌳️tree-emphasis/🔣️.json";
import tree from "../🧫️fixtures/🌳️tree-emphasis/🔣️.json";
import contourSchema from "../../🧬️schema/🖼️window-contour/🔣️.json";
import contour from "../🧫️fixtures/🖼️window-contour/🔣️.json";
import dragSchema from "../../🧬️schema/🪟️drag-preview/🔣️.json";
import drag from "../🧫️fixtures/🪟️drag-preview/🔣️.json";

test("language-agnostic terminal emphasis fixtures satisfy their schemas", () => {
  const oracle = new Ajv2020({ strict: false, allErrors: true });
  for (const [schema, fixture] of [[chromeSchema, chrome], [treeSchema, tree], [contourSchema, contour], [dragSchema, drag]]) {
    const validate = oracle.compile(schema);
    expect(validate(fixture), JSON.stringify(validate.errors)).toBe(true);
  }
});

test("destination preview fixtures cover placements, overflow and source lifecycle", () => {
  expect(new Set(drag.cases.map(fixture => fixture.name)).size).toBe(drag.cases.length);
  expect(new Set(drag.cases.map(fixture => fixture.placement))).toEqual(new Set(["top-left", "top-right", "bottom-left", "bottom-right", "left", "right", "top", "bottom", "reorder", "overflow-next"]));
  expect(drag.cases.some(fixture => fixture.sourcePeer)).toBe(true);
  expect(drag.cases.some(fixture => !fixture.sourcePeer && !fixture.sameStack)).toBe(true);
  expect(drag.cases.some(fixture => fixture.sameStack && fixture.placement === "reorder")).toBe(true);
  expect(drag.cases.some(fixture => fixture.compact)).toBe(true);
  expect(drag.handle.unicode).toHaveLength(1);
  expect(drag.handle.ascii).toHaveLength(1);
});

test("window contour fixtures keep every chip inside one rectangular box and distinguish frame and chip color ownership", () => {
  for (const fixture of contour.cases) {
    expect(fixture.active).toBeLessThan(fixture.tabs.length);
    expect(fixture.bodyRole).toBe(fixture.emphasized ? "emphasized" : fixture.focused ? "active" : "normal");
    const [width, height] = fixture.size;
    expect("body" in fixture).toBe(false);
    if (fixture.mode === "flat") continue;
    expect(height).toBeGreaterThanOrEqual(3);
    for (const tab of fixture.rendered ?? fixture.tabs) expect(tab.x + tab.width).toBeLessThanOrEqual(width);
  }
});
