/** 👆️ A canvas whose meta layer says the host selects (`pickSelect`) sends `interactionSelect` for a click: the target is the layer's `pickId`, the topmost filled area wins, empty canvas clears, and a canvas without the flag sends nothing. The oracle for "which layer holds the point" is `d3-polygon`. */
import { polygonContains } from "d3-polygon";
import { describe, expect, it } from "vitest";
import type { CanvasLayerRecord } from "../../🖍️layer-paint/🟦️.ts";
import { pickSelectArgs, picksOnClick } from "../../🎯️local-select/🟦️.ts";
import fixture from "../../🎯️local-select/🧪️tests/🧫️fixtures/👆️pick-select.json";

type Point = [number, number];
const layers = fixture.layers as unknown as CanvasLayerRecord[];

describe("host selection on click", () => {
  it("selects the topmost target holding the point and nothing over empty canvas", () => {
    fixture.points.forEach((point, at) => {
      const top = fixture.rings.map((ring, index) => ({ index, held: polygonContains(ring as Point[], point as Point) })).filter((entry) => entry.held).at(-1);
      expect(top ? fixture.pickIds[top.index] : null).toBe(fixture.picked[at]);
      const targets = top ? [{ granularity: "node", id: fixture.pickIds[top.index] }] : [];
      expect(pickSelectArgs(layers, point as Point, 0, "replace")).toEqual({ domainId: "graph", targets: JSON.stringify(targets), merge: "replace", method: "pick" });
    });
  });

  it("lets the topmost target within the pick tolerance win over the area below", () => {
    for (const { at, tolerance, picked } of fixture.near) {
      const targets = picked === null ? [] : [{ granularity: "node", id: picked }];
      expect(pickSelectArgs(layers, at as Point, tolerance, "replace")?.targets).toBe(JSON.stringify(targets));
    }
  });

  it("passes the merge mode through and stays silent without the flag", () => {
    expect(pickSelectArgs(layers, [2, 2], 0, "additive")?.merge).toBe("additive");
    const plain = layers.slice(1);
    expect(picksOnClick(plain)).toBe(false);
    expect(pickSelectArgs(plain, [2, 2], 0, "replace")).toBeNull();
  });
});
