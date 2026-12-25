/** 📱️ The order of the tabs a phone lists in its one panel. */
import { describe, expect, it } from "vitest";
import { ANCHORS, type PanelDock } from "@semio-tech/ui-react";
import fixture from "./🔣️.json";
import { mobileAnchorTabsV1 } from "../🟦️.ts";

describe("the phone's tab strip", () => {
  it("lists panel after panel, each in its own order", () => {
    const anchors = Object.fromEntries(ANCHORS.map((anchor) => [anchor, (fixture.anchors as Record<string, { id: string; order: number }[]>)[anchor] ?? []]));
    const strip = mobileAnchorTabsV1({ anchors } as unknown as PanelDock);
    expect(strip.map((tab) => tab.id)).toEqual(fixture.strip);
    expect([...strip].sort((left, right) => (left.order ?? 0) - (right.order ?? 0))).toEqual(strip);
  });
});
