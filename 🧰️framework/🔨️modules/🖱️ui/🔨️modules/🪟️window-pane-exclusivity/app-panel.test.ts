import { describe, expect, test } from "vitest";
import Ajv from "ajv/dist/2020.js";
import polygonClipping from "polygon-clipping";
import cases from "./app-panel.cases.json";
import schema from "./app-panel.schema.json";
import { appPanelEdgeV1, appPanelEscapeTargetV1, appPanelSpanV1, appPanelsToCloseV1 } from "./🟦️.ts";
import type { Anchor } from "../⚓️panel-anchor/🟦️.ts";

type Entry = (typeof cases.cases)[number];

const oracle = (entry: Entry): readonly string[] => {
  const cover = (anchor: string, widthPx: number) => {
    const width = Math.min(widthPx, entry.host.widthPx);
    const left = anchor.endsWith("left") ? 0 : anchor.endsWith("right") ? entry.host.widthPx - width : (entry.host.widthPx - width) / 2;
    return (x: number) => x >= left && x < left + width;
  };
  const opening = cover(entry.opening.anchor, entry.opening.widthPx);
  const edge = (anchor: string) => anchor.split("-")[0];
  return entry.open
    .filter((panel) => edge(panel.anchor) === edge(entry.opening.anchor) && panel.anchor !== entry.opening.anchor)
    .filter((panel) => {
      const covers = cover(panel.anchor, panel.widthPx);
      for (let x = 0; x < entry.host.widthPx; x += 0.5) if (opening(x) && covers(x)) return true;
      return false;
    })
    .map((panel) => panel.anchor);
};

const clipped = (entry: Entry): readonly string[] => {
  const polygon = (anchor: string, widthPx: number): [number, number][][] => {
    const width = Math.min(widthPx, entry.host.widthPx);
    const left = anchor.endsWith("left") ? 0 : anchor.endsWith("right") ? entry.host.widthPx - width : (entry.host.widthPx - width) / 2;
    return [[[left, 0], [left + width, 0], [left + width, 1], [left, 1], [left, 0]]];
  };
  const edge = (anchor: string) => anchor.split("-")[0];
  return entry.open
    .filter((panel) => edge(panel.anchor) === edge(entry.opening.anchor) && panel.anchor !== entry.opening.anchor)
    .filter((panel) => polygonClipping.intersection(polygon(panel.anchor, panel.widthPx), polygon(entry.opening.anchor, entry.opening.widthPx)).length > 0)
    .map((panel) => panel.anchor);
};

describe("app panel exclusivity", () => {
  test("neutral app panel schema", () => expect(new Ajv().validate(schema, cases)).toBe(true));
  test("edges", () => {
    expect(appPanelEdgeV1("bottom-middle")).toBe("bottom");
    expect(appPanelEdgeV1("top-right")).toBe("top");
    expect(appPanelEdgeV1("left-middle")).toBe("left");
    expect(appPanelEdgeV1("right-middle")).toBe("right");
  });
  for (const entry of cases.cases) test(entry.name, () => {
    const span = (panel: { anchor: string; widthPx: number }) => appPanelSpanV1(panel.anchor as Anchor, panel.widthPx, entry.host.leftPx, entry.host.widthPx);
    expect(appPanelsToCloseV1(span(entry.opening), entry.open.map(span))).toEqual(entry.closes);
    expect(clipped({ ...entry, host: { ...entry.host, leftPx: 0 } })).toEqual(entry.closes);
    expect(oracle({ ...entry, host: { ...entry.host, leftPx: 0 } })).toEqual(entry.closes);
    const open = new Set<string>([...entry.open.map((panel) => panel.anchor).filter((anchor) => !entry.closes.includes(anchor)), entry.opening.anchor]);
    expect(appPanelEscapeTargetV1(entry.escape.order as Anchor[], (anchor) => open.has(anchor))).toBe(entry.escape.target);
  });
});
