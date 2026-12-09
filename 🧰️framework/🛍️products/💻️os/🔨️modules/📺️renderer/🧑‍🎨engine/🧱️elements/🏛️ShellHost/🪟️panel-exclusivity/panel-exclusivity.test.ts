import { describe, expect, test } from "vitest";
import cases from "./panel-exclusivity.cases.json";
import { panelOpenClosesV1 } from "./🟦️.ts";
import { ANCHORS, type Anchor } from "@semio-tech/ui-react";

describe("shell panel exclusivity", () => {
  for (const entry of cases.cases) test(entry.name, () => {
    const visible = Object.fromEntries(ANCHORS.map((anchor) => [anchor, entry.visible.includes(anchor)])) as Record<Anchor, boolean>;
    const requestedWidthPx = Object.fromEntries(ANCHORS.map((anchor) => [anchor, entry.requestedWidthPx])) as Record<Anchor, number>;
    expect(panelOpenClosesV1(entry.opening as Anchor, { host: entry.host, visible, measuredWidthPx: entry.measuredWidthPx, requestedWidthPx, lastWidthPx: entry.lastWidthPx })).toEqual(entry.closes);
  });
});
