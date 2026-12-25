/** 🎨️ `TiledMapHost` theme colours, wheel travel and cluster hits against their language-neutral fixtures. */
import { describe, expect, it } from "vitest";
import { parseMapCssColor } from "../../🎨️map-theme/🟦️.ts";
import { mapWheelTravelPx } from "../../🎡️map-wheel/🟦️.ts";
import { parseMapClusterCamera, parseMapHoveredFeature } from "../../📐️map-parsing/🟦️.ts";
import theme from "../🧫️fixtures/🎨️map-theme/🔣️.json";
import wheel from "../../../../../../../../../🔨️modules/🗺️surface/🗺️tiled-map/🧪️tests/🧫️fixtures/🎡️wheel-zoom/🔣️.json";

describe("🎨️ tiled map theme colours", () => {
  it.each(theme.cases)("reads $css", ({ css, rgba }) => {
    const read = parseMapCssColor(css);
    if (rgba === null) return expect(read).toBeNull();
    read!.forEach((channel, index) => expect(Math.abs(channel - rgba[index])).toBeLessThanOrEqual(3));
  });
});

describe("🎡️ tiled map wheel travel", () => {
  it.each(wheel.events)("turns $deltaY in mode $deltaMode into $px px", ({ px, ...event }) => {
    expect(mapWheelTravelPx(event)).toBeCloseTo(px, 9);
  });
});

describe("🫧️ tiled map cluster hits", () => {
  it("frames a cluster and never hovers it", () => {
    const hit = JSON.stringify({ kind: "cluster", id: "a", count: 3, camera: [1, -2, 500] });
    expect(parseMapClusterCamera(hit)).toEqual({ x: 1, y: -2, zoom: 500 });
    expect(parseMapHoveredFeature(hit)).toBeNull();
    for (const miss of ["null", "{", JSON.stringify({ kind: "position", id: "a" })]) expect(parseMapClusterCamera(miss)).toBeNull();
  });
});
