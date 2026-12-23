// @vitest-environment jsdom
/** 🧪️ Display matching, bounds, placement and markup against shared cases, the plot range checked by d3-array and the markup by axe-core. */

import * as React from "react";
import { cleanup, render } from "@testing-library/react";
import axe from "axe-core";
import { extent } from "d3-array";
import { afterEach, describe, expect, it } from "vitest";
import { type AppCatalogueDisplay } from "@semio-tech/framework";
import fixture from "../🧫️fixtures/🔣️.json";
import { boxIndex, overlaps, screenRect, type Box } from "../../🗒️annotations/🟦️.ts";
import { DisplayLayer } from "../🖱️layer/🟦️.tsx";
import { DISPLAY_LIMIT, DISPLAY_POINTS, DISPLAY_ROWS, displayContent, displayFor, displayPlaces } from "../🟦️.ts";

afterEach(cleanup);
const displays = fixture.displays as AppCatalogueDisplay[];
const list = (count: number) => Object.fromEntries([["$schema", "list"], ...Array.from({ length: count }, (_, at) => [String(at), (at * 37) % 101])]);

describe("flow displays", () => {
  it("chooses the channel declaration over the type declaration", () => {
    for (const row of fixture.matches) expect(displayFor(displays, row.operator, row.channel, row.value)?.kind ?? null).toBe(row.expected);
  });

  it("builds the content of each kind and keeps it bounded", async () => {
    for (const row of fixture.contents) expect(displayContent(row.kind as AppCatalogueDisplay["kind"], row.value)).toEqual(row.expected);
    const svg = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 2 2"><path d="M0 0L1 1" stroke="#000"/></svg>';
    const picture = displayContent("image", { $schema: "text", value: svg });
    expect(picture.kind).toBe("image");
    expect(await (await fetch((picture as { src: string }).src)).text()).toBe(svg);
    const long = displayContent("table", list(10000));
    expect(long.kind === "table" && [long.rows.length, long.total]).toEqual([DISPLAY_ROWS, 10000]);
    const plot = displayContent("chart", list(10000));
    expect(plot.kind === "chart" && plot.points.length <= DISPLAY_POINTS).toBe(true);
    expect(plot.kind === "chart" && [plot.low, plot.high]).toEqual(plot.kind === "chart" ? extent(plot.points) : []);
  });

  it("places only visible nodes, degrades with zoom and covers nothing", () => {
    const boxes: Box[] = Array.from({ length: 2000 }, (_, at) => ({ id: `n${at}`, left: (at % 50) * 300, top: Math.floor(at / 50) * 250, width: 120, height: 60 }));
    const near = boxIndex(boxes);
    const wanted = new Map(boxes.map((box) => [box.id, "out"]));
    const size = { w: 1200, h: 800 };
    expect(displayPlaces(wanted, boxes, near, { x: 0, y: 0, zoom: 0.5 }, size)).toEqual([]);
    for (const [zoom, level] of [[0.7, "chip"], [1, "panel"]] as const) {
      const places = displayPlaces(wanted, boxes, near, { x: 0, y: 0, zoom }, size);
      expect(places.length).toBeGreaterThan(0);
      expect(places.length).toBeLessThanOrEqual(DISPLAY_LIMIT);
      expect(new Set(places.map((place) => place.level))).toEqual(new Set([level]));
      for (const place of places) for (const box of boxes) if (box.id !== place.nodeId) expect(overlaps(place.rect, screenRect(box, { x: 0, y: 0, zoom }, size))).toBe(false);
    }
  });

  it("draws the declared display of a computed value and passes axe", async () => {
    const catalogue = { extensions: [{ id: "list", name: "List", displays }] };
    const host = JSON.stringify({ widgets: [{ id: "a", neuronKind: "list.series" }, { id: "b", neuronKind: "list.sort" }] });
    const evalJson = JSON.stringify({ version: 1, channels: { a: { out: { series: list(4) } }, b: { out: { sorted: list(20) } } } });
    const nodes = [{ id: "a", x: -200, y: 0, width: 140, height: 60, label: "Series" }, { id: "b", x: 200, y: 0, width: 140, height: 60, label: "Sort" }];
    const { container } = render(<DisplayLayer catalogue={catalogue} nodes={nodes} hostSnapshotJson={host} evalJson={evalJson} camera={{ x: 0, y: 0, zoom: 1 }} size={{ w: 1200, h: 800 }} language="en" />);
    expect([...container.querySelectorAll("[data-graph-display]")].map((element) => [element.getAttribute("data-graph-display"), element.getAttribute("data-display-kind")])).toEqual([["a", "chart"], ["b", "table"]]);
    expect(container.textContent).toContain("+12 more");
    expect((await axe.run(container, { rules: { "color-contrast": { enabled: false }, region: { enabled: false } } })).violations).toEqual([]);
  });
});
