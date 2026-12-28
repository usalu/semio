// @vitest-environment jsdom

import { render } from "@testing-library/react";
import * as React from "react";
import { Box2, Vector2 } from "three";
import { expect, it } from "vitest";
import { publishShellChromePanelBox, safeAreaBoxFromRect, useChromePanelSafeArea } from "../🟦️.tsx";
import fixture from "./🔣️fractional-host.json";

const rect = ([x = 0, y = 0, width = 0, height = 0]: readonly number[], shift = 0) => new DOMRect(x + shift, y, width, height);

it("fits the measured pane inside its host and clears the dock interior by Three.js bounds", () => {
  const box = (bounds: readonly number[]) => {
    const { left, top, right, bottom } = rect(bounds);
    return new Box2(new Vector2(left, top), new Vector2(right, bottom));
  };
  const pane = box(fixture.pane).translate(new Vector2(fixture.expectedInline, 0));
  expect(box(fixture.host).containsBox(pane)).toBe(true);
  expect(box(fixture.dock).intersect(pane).getSize(new Vector2()).x).toBe(0);
  expect(box(fixture.centeredChip).intersect(pane).getSize(new Vector2()).x).toBeGreaterThan(0);
  const beyondChip = box(fixture.pane).translate(new Vector2(fixture.expectedBesideChip, 0));
  expect(box(fixture.host).containsBox(beyondChip)).toBe(true);
  expect(box(fixture.centeredChip).intersect(beyondChip).getSize(new Vector2()).x).toBe(0);
  const beyondExpanded = box(fixture.pane).translate(new Vector2(fixture.expectedBesideExpandedSearch, 0));
  expect(box(fixture.host).containsBox(beyondExpanded)).toBe(true);
  expect(box(fixture.searchWrapper).intersect(beyondExpanded).getSize(new Vector2()).x).toBe(0);
});

it.each([
  { title: "clears the dock", center: false, foldedSearch: false, expanded: false, expected: fixture.expectedInline },
  { title: "also clears the folded search chip", center: true, foldedSearch: true, expanded: false, expected: fixture.expectedBesideChip },
  { title: "keeps the expanded pane's fold control clear", center: true, foldedSearch: true, expanded: true, expected: fixture.expectedBesideChip },
  { title: "clears the search body while it is open", center: true, foldedSearch: false, expanded: false, expected: fixture.expectedBesideExpandedSearch },
])("$title at a fractional host origin", ({ center, foldedSearch, expanded, expected }) => {
  const dock = rect(fixture.dock);
  publishShellChromePanelBox(undefined, "fractional-host-dock", "top-left", safeAreaBoxFromRect(dock));
  const priorityPane = center ? document.createElement("div") : undefined;
  if (priorityPane) {
    if (foldedSearch) priorityPane.dataset.folded = "true";
    priorityPane.getBoundingClientRect = () => rect(fixture.searchWrapper);
    const searchToggle = document.createElement("button");
    searchToggle.dataset.slot = "window-pane-chrome-toggle";
    searchToggle.getBoundingClientRect = () => rect(fixture.centeredChip);
    priorityPane.append(searchToggle);
  }
  const Probe = () => {
    const hostRef = React.useRef<HTMLDivElement>(null);
    const affordanceRef = React.useRef<HTMLDivElement>(null);
    const area = useChromePanelSafeArea({
      hostRef, affordanceRef, anchor: "top-left", yieldAxis: "either", gapPx: -0.5, headPx: 32,
      priorityPane, openBodyShare: expanded ? 0.6 : undefined,
    });
    return <div ref={element => {
      hostRef.current = element;
      if (element) element.getBoundingClientRect = () => rect(fixture.host);
    }}><div data-reserve={area.inlinePx} ref={element => {
      affordanceRef.current = element;
      if (element) element.getBoundingClientRect = () => rect(expanded ? [0, fixture.pane[1]!, 320, 130] : fixture.pane, Number(element.dataset.reserve));
    }}><button data-slot="window-pane-chrome-toggle" ref={element => {
      if (element) element.getBoundingClientRect = () => rect(fixture.pane, Number(element.parentElement?.dataset.reserve));
    }}>Actions</button></div></div>;
  };
  const view = render(<Probe />);
  try {
    expect(view.container.querySelector("[data-reserve]")?.getAttribute("data-reserve")).toBe(String(expected));
  } finally {
    view.unmount();
    publishShellChromePanelBox(undefined, "fractional-host-dock", "top-left", null);
  }
});
