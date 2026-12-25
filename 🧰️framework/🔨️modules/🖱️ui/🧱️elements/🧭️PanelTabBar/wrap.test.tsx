/** 🪜️ Laws of the open anchored panel's tab strip on the neutral wrap fixture. */
import * as React from "react";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { afterEach, beforeAll, describe, expect, it } from "vitest";
import { cleanup, render } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { PanelTabBar, singleTreeLeaf } from "./🟦️.tsx";
import { Panel } from "../🖼️Panel/🟦️.tsx";
import { computeTabDockDropZone } from "../../🎯️targets/⚛️react/🧲️panel-dock/🟦️.tsx";

const fixture = JSON.parse(readFileSync(resolve(import.meta.dirname, "wrap.cases.json"), "utf8")) as {
  panelWidth: number;
  strips: { locale: string; tabs: string[] }[];
  drop: { row: number[]; buttons: [string, number, number, number, number][]; points: { name: string; at: [number, number]; index: number }[] };
};
const Stub = (): null => null;
const leaves = (names: readonly string[]) => names.map((name, order) => singleTreeLeaf({ id: `tab-${order}`, icon: Stub, name, order, tree: { sections: [] } }));
const classes = (element: Element) => element.className.split(/\s+/);

describe("🪜️ the anchored panel tab strip keeps to the panel", () => {
  beforeAll(() => {
    Element.prototype.scrollIntoView = () => undefined;
  });
  afterEach(cleanup);

  for (const { locale, tabs } of fixture.strips) {
    it(`wraps on an opaque ground instead of scrolling or overhanging in ${locale}`, () => {
      const view = render(<Panel anchor="top-right" visible size={fixture.panelWidth} tabs={leaves(tabs)} />);
      const frame = view.container.querySelector('[data-slot="panel-tab-frame"]')!;
      const row = view.container.querySelector('[data-slot="panel-tabs"]')!;
      expect(classes(frame)).toEqual(expect.arrayContaining(["min-w-0", "shrink", "max-w-full", "ui-surface", "min-h-[var(--panel-header-height)]"]));
      expect(classes(frame)).not.toContain("shrink-0");
      expect(classes(frame)).not.toContain("h-[var(--panel-header-height)]");
      expect(classes(row)).toContain("flex-wrap");
      expect(classes(row).filter((name) => name === "overflow-x-auto" || name === "ui-scrollbar-hidden")).toEqual([]);
      for (const button of row.querySelectorAll("button")) expect(classes(button)).toContain("min-h-[var(--panel-header-height)]");
    });

    it(`reaches every tab by keyboard in declared order in ${locale}`, async () => {
      const view = render(<Panel anchor="top-right" visible size={fixture.panelWidth} tabs={leaves(tabs)} />);
      const buttons = [...view.container.querySelectorAll<HTMLElement>('[data-slot="panel-tab-button"]')];
      expect(buttons.map((button) => button.textContent)).toEqual(tabs);
      buttons[0]!.focus();
      const user = userEvent.setup();
      for (const button of buttons.slice(1)) {
        await user.tab();
        expect(document.activeElement).toBe(button);
      }
    });
  }

  it("leaves a strip hosted in a shell band on one row of the band's height", () => {
    const { container } = render(<PanelTabBar variant="panel" tabs={leaves(fixture.strips[0]!.tabs)} activePath={[]} onActivePathChange={() => {}} />);
    expect(classes(container.querySelector('[data-slot="panel-tab-frame"]')!)).toContain("h-[var(--panel-header-height)]");
    expect(classes(container.querySelector('[data-slot="panel-tabs"]')!)).not.toContain("flex-wrap");
  });

  for (const point of fixture.drop.points) it(`drops on the row under the pointer: ${point.name}`, () => {
    const box = ([left, top, right, bottom]: number[]) => new DOMRect(left, top, right! - left!, bottom! - top!);
    const row = document.createElement("div");
    row.getBoundingClientRect = () => box(fixture.drop.row);
    for (const [id, ...rect] of fixture.drop.buttons) {
      const button = document.createElement("button");
      button.dataset.tabId = id;
      button.getBoundingClientRect = () => box(rect);
      row.append(button);
    }
    expect(computeTabDockDropZone(...point.at, [{ anchor: "top-right", parentPath: [], rowElement: row }], new Set())).toEqual({ kind: "insert", anchor: "top-right", parentPath: [], index: point.index });
  });
});
