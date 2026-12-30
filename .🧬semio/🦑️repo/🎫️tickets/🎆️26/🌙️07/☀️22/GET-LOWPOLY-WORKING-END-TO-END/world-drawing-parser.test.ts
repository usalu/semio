import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { worldDrawingPlanesV1 } from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/🎬️scene/🌐️world3d/✏️drawing-plane/🟦️.ts";

test("the drawing host names the authored parser and parses its wire data", () => {
  const source = readFileSync("/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/✏️drawing-planes/🟦️.tsx", "utf8");
  expect(source.includes("worldDrawingPlanesV1(planesJson)")).toBe(true);
  const rows = worldDrawingPlanesV1(JSON.stringify([{ id: "plane", origin: [0, 0, 0], axisX: [1, 0, 0], axisY: [0, 1, 0], layers: [] }, { id: "bad", origin: [0, 0, 0], axisX: [0, 0, 0], axisY: [0, 1, 0], layers: [] }]));
  expect(rows.map(row => row.id)).toEqual(["plane"]);
});
